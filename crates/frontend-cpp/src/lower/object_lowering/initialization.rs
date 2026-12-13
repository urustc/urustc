use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn anonymous_object(
        &self,
        object: Value,
        from: &mut Option<&'u ClassEntity>,
        to: Option<&'u ClassEntity>,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let (Some(from_cls), Some(to_cls)) = (*from, to) else {
            return Ok(object);
        };
        if ptr::eq(from_cls, to_cls) || (!from_cls.anonymous.get() && !to_cls.anonymous.get()) {
            return Ok(object);
        }
        let mut from_offset = 0;
        let mut to_offset = 0;
        // Preserve separate left home then right home demands.
        let from_home = crate::compat::cpp_try!(self.lowering_.anonymous_home(
            from_cls,
            &mut from_offset,
            location
        ));
        let to_home = crate::compat::cpp_try!(self.lowering_.anonymous_home(
            to_cls,
            &mut to_offset,
            location
        ));
        if !ptr::eq(from_home, to_home) {
            return Ok(object);
        }
        *from = Some(to_cls);
        if from_offset == to_offset {
            return Ok(object);
        }
        let offset = crate::compat::cpp_try!(self.integer(
            IrType::scalar(IrKind::I64),
            to_offset.wrapping_sub(from_offset),
        ));
        Ok(crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            super::super::ir_symbol_model_h::IPK_NONE.0,
            object,
            &offset,
        ))
        .value)
    }
    pub fn object_pointer_as(
        &self,
        typed: &'u ClassEntity,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let mut from = self.object_class_current();
        let object = crate::compat::cpp_try!(self.object_pointer(location));
        self.anonymous_object(object, &mut from, Some(typed), location)
    }
    #[inline(never)]
    pub fn initialize_from(
        &self,
        expr: Node<'u, Expr>,
        conversion: Option<&'u Conversion>,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if let Some(conversion) = conversion
            && let Some(constructor) = conversion.constructor.borrow()
            && constructor.constructor.get()
            && constructor.is_consteval().get()
        {
            let Some(value) = self.lowering_.immediate_conversion(Some(expr)) else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an immediate constructor conversion without a constant result",
                ))
                .into());
            };
            let mut source: Place = zeroed();
            source.storage = Value::symbol(crate::compat::cpp_try!(
                self.lowering_.constant_temporary(Some(value), location)
            ));
            let address = crate::compat::cpp_try!(self.address_of(&source));
            return self.copy_object(value.r#type(), address, object, location);
        }
        if Self::conversion_function(conversion) {
            let conversion = conversion.must();
            let function = conversion.constructor.borrow().must();
            let after = conversion.after.borrow();
            let constructor = after.and_then(|after| after.constructor.borrow());
            let Some(constructor) = constructor else {
                let normalized = WithoutParentheses(expr);
                crate::compat::cpp_try!(self.call_conversion(
                    expr,
                    normalized.get().facts.get().must(),
                    function,
                    object,
                ));
                return Ok(());
            };
            let returned = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            let result = if returned.is_reference() {
                let normalized = WithoutParentheses(expr);
                crate::compat::cpp_try!(self.call_conversion(
                    expr,
                    normalized.get().facts.get().must(),
                    function,
                    Value::none(),
                ))
                .value
            } else {
                crate::compat::cpp_try!(self.conversion_temporary(expr, function, false))
            };
            let parameter = constructor
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_list()[0];
            let source = if after
                .must()
                .argument
                .borrow()
                .is_some_and(|arg| arg.second == ValueConversion::DerivedToBase)
            {
                let address = if returned.is_reference() {
                    result
                } else {
                    crate::compat::cpp_try!(self.slot_address_again(result))
                };
                crate::compat::cpp_try!(
                    self.to_base(
                        address,
                        ClassOfRef(if returned.is_reference() {
                            returned.element_type().must()
                        } else {
                            returned
                        })
                        .must(),
                        ClassOfRef(parameter.element_type().must()).must(),
                        location,
                        BaseAccess::Table,
                    )
                )
            } else {
                result
            };
            crate::compat::cpp_try!(self.construct_from(constructor, object, source, location));
            return Ok(());
        }
        let e = WithoutParentheses(expr);
        if let Some(conversion) = conversion
            && let Some(constructor) = conversion.constructor.borrow()
        {
            let entity = ClassOfRef(
                constructor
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
            let mut count = 0;
            if let Some(list) = e.downcast::<BracedInitList>()
                && list.elements.is_empty()
                && constructor.implicit.get()
                && constructor.constructor.get()
                && IsAggregateClass(entity)
                && crate::compat::cpp_try!(self.helper_shape(entity, Some(list), &mut count))
            {
                let mut next = 0;
                crate::compat::cpp_try!(self.aggregate_helper_call(
                    entity,
                    count,
                    object,
                    (Some(list), &mut next),
                    location,
                    0,
                ));
                return Ok(());
            }
            let elision = crate::compat::cpp_try!(self.elidable_source(expr, Some(constructor)));
            crate::compat::cpp_try!(self.call_constructor(
                constructor,
                object,
                expr,
                conversion.argument.borrow(),
                location,
                elision,
            ));
            return Ok(());
        }
        let facts = e.get().facts.get().must();
        if facts.category() != ValueCategory::PRValue {
            let source_type = facts.r#type.get().must();
            if source_type.cv & kAtomic != 0 && self.lowering_.analyzer().c_source() {
                let value = self.load_glvalue(e)?;
                let mut target: Place = zeroed();
                target.storage = object;
                self.store(value.r#type, &value, &target)?;
                return Ok(());
            }
            let target = ClassOfRef(
                conversion
                    .and_then(|conversion| conversion.result.borrow())
                    .unwrap_or(source_type),
            )
            .must();
            let c_source = self.lowering_.analyzer().c_source();
            let address = self.address(e)?;
            let source = if c_source {
                address
            } else {
                self.to_base(
                    address,
                    ClassOfRef(source_type).must(),
                    target,
                    location,
                    BaseAccess::Table,
                )?
            };
            if source_type.cv & kVolatile != 0 && c_source {
                self.copy_volatile_record(source_type, source, object, true, false, location)?;
            } else if !target.empty.get() {
                crate::compat::cpp_try!(self.copy_object(
                    target.base.r#type.get(),
                    source,
                    object,
                    location,
                ));
            }
            return Ok(());
        }
        self.materialize(e, object, location)
    }
    #[inline(never)]
    pub fn construct(
        &self,
        ty: &'u Type,
        object: Value,
        init: Option<RefNode<'u, Initializer>>,
        constructor: Option<&'u FunctionEntity>,
        variant: EntryVariant,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        self.construct_view(
            ty,
            object,
            init.map(InitView::Initializer),
            constructor,
            variant,
            location,
        )
    }
    pub(super) fn construct_view(
        &self,
        ty: &'u Type,
        object: Value,
        init: Option<InitView<'_, 'u>>,
        constructor: Option<&'u FunctionEntity>,
        variant: EntryVariant,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if variant == EntryVariant::Base
            && let Some(constructor) = constructor
            && constructor.inherits_virtual.get()
        {
            return self.forward_parameters(constructor, object, location);
        }
        let Some(init) = init else {
            if let Some(constructor) = constructor
                && !constructor.trivial.get()
            {
                crate::compat::cpp_try!(self.call_special(
                    constructor,
                    variant,
                    object,
                    &[],
                    location,
                    false,
                ));
            }
            return Ok(());
        };
        let list = init.braced_list();
        if ty.cv & kAtomic != 0
            && ty.kind == TypeKind::Class
            && self.lowering_.analyzer().c_source()
            && CInitializerOf(list.map(Node::upcast)).is_none()
        {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: object,
                first_step: self.path_steps_.len(),
            };
            self.initialize_c_atomic_padding(ty, &path)?;
        }
        if let Some(list) = list {
            if let Some(result_source) = list.get().result_source.node() {
                return self.materialize(result_source, object, location);
            }
            if constructor.is_none()
                && list
                    .get()
                    .base_
                    .facts
                    .get()
                    .is_some_and(|facts| facts.single_class_element())
            {
                let element = list.get().elements.as_nodes()[0].must();
                return self.materialize(element, object, location);
            }
            if list
                .get()
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.flags() & kInitializerList != 0)
            {
                if let Some(constructor) = constructor {
                    crate::compat::cpp_try!(self.list_constructor_call(
                        constructor,
                        variant,
                        object,
                        list,
                        location,
                    ));
                } else {
                    crate::compat::cpp_try!(self.initializer_list_object(
                        list,
                        object,
                        ClassOfRef(list.get().base_.facts.get().must().r#type.get().must()),
                        None,
                        false,
                        location,
                    ));
                }
                return Ok(());
            }
            if constructor.is_none() && ty.unqualified_type().kind == TypeKind::Class {
                let path = AddressPath {
                    root: AddressPathRoot::Value,
                    base: object,
                    first_step: self.path_steps_.len(),
                };
                crate::compat::cpp_try!(self.aggregate_object(
                    ty,
                    &path,
                    Some(list),
                    false,
                    location
                ));
            } else if constructor.is_none() {
                crate::compat::cpp_try!(self.initialize_object(
                    ty,
                    object,
                    list.upcast(),
                    location,
                ));
            } else if list.elements.is_empty() {
                crate::compat::cpp_try!(self.value_initialize(
                    ty,
                    object,
                    constructor,
                    variant,
                    location,
                ));
            } else {
                crate::compat::cpp_try!(self.call_special(
                    constructor.must(),
                    variant,
                    object,
                    list.get().elements.as_nodes(),
                    location,
                    false,
                ));
            }
            return Ok(());
        }
        if init.kind() == InitializerKind::Parenthesized {
            let arguments = init.arguments();
            if arguments.is_empty() {
                crate::compat::cpp_try!(self.value_initialize(
                    ty,
                    object,
                    constructor,
                    variant,
                    location,
                ));
            } else if let Some(constructor) = constructor {
                crate::compat::cpp_try!(self.call_special(
                    constructor,
                    variant,
                    object,
                    arguments,
                    location,
                    false,
                ));
            } else {
                let source = arguments[0].must();
                let conversion = WithoutParentheses(source)
                    .get()
                    .facts
                    .get()
                    .must()
                    .conversion
                    .borrow();
                if Self::conversion_function(conversion) {
                    crate::compat::cpp_try!(
                        self.initialize_from(source, conversion, object, location)
                    );
                } else {
                    crate::compat::cpp_try!(self.materialize(source, object, location));
                }
            }
            return Ok(());
        }
        let expr = init.expression().must();
        let Some(constructor) = constructor else {
            let source = WithoutParentheses(expr);
            let facts = source.get().facts.get().must();
            let conversion = facts.conversion.borrow();
            if ty.cv & kVolatile != 0
                && ClassOfRef(ty).is_some()
                && self.lowering_.analyzer().c_source()
            {
                let lvalue = facts.category() == ValueCategory::LValue;
                let source_type = facts.r#type.get().must();
                let atomic = lvalue && source_type.cv & kAtomic != 0;
                let value = if lvalue && !atomic {
                    self.address(source)?
                } else {
                    self.temporary_object(source, false, SlotKind::Tmpobj)?
                };
                self.copy_volatile_record(
                    ty,
                    value,
                    object,
                    lvalue && !atomic && source_type.cv & kVolatile != 0,
                    true,
                    location,
                )?;
            } else if Self::conversion_function(conversion) {
                crate::compat::cpp_try!(self.initialize_from(expr, conversion, object, location));
            } else {
                crate::compat::cpp_try!(self.materialize(expr, object, location));
            }
            return Ok(());
        };
        let single = [Some(expr)];
        let elision = crate::compat::cpp_try!(self.elidable_source(expr, Some(constructor)));
        self.call_special(constructor, variant, object, &single, location, elision)
    }
    pub fn materialize_prvalue(
        &self,
        expr: Node<'u, Expr>,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let expression = WithoutParentheses(expr);
        if let Some(selection) = expression.downcast::<SelectionExpr>() {
            return self.materialize_prvalue(
                selection.get().selected.node().must(),
                object,
                location,
            );
        }
        if expression.kind == ExprKind::Coroutine {
            let resume = crate::compat::cpp_try!(self.lower_coroutine_await(expression));
            return self.materialize_prvalue(resume, object, location);
        }
        let facts = expression.get().facts.get();
        if expression.kind == ExprKind::Cast
            && let Some(plan) = CInitializerOf(Some(expression))
        {
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: object,
                first_step: self.path_steps_.len(),
            };
            return self.c_initialize(
                plan,
                None,
                &path,
                facts.must().r#type.get().must().cv,
                location,
                false,
            );
        }
        if self.lowering_.analyzer().c_source() {
            let facts = facts.must();
            let fact_type = facts.r#type.get().must();
            if ClassOfRef(fact_type).is_some() {
                if facts.category() == ValueCategory::LValue && fact_type.cv & kVolatile != 0 {
                    return self.initialize_from(
                        expression,
                        facts.conversion.borrow(),
                        object,
                        location,
                    );
                }
                if facts.category() == ValueCategory::LValue || expression.kind == ExprKind::Assign
                {
                    let mut target: Place = zeroed();
                    target.storage = object;
                    let value = self.rvalue(expression)?;
                    return self.store(value.r#type, &value, &target);
                }
            }
        }
        if let Some(binary) = expression.downcast::<BinaryExpr>() {
            let facts = facts.must();
            if facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
            {
                return self.materialize_prvalue(facts.replacement().must(), object, location);
            }
            if binary.op == TokenKind::OP_SPACESHIP
                && facts.flags() & (kOperatorCall | kUserConverted) == 0
            {
                let plan = binary.get().base_.facts.get().must().comparison().must();
                let plan_operand = plan.operand.get().must();
                let plan_values = plan.value_nodes();
                let left = crate::compat::cpp_try!(self.operand(
                    binary.get().left.get().must(),
                    ConversionContext::Comparison,
                ));
                let right = crate::compat::cpp_try!(self.operand(
                    binary.get().right.get().must(),
                    ConversionContext::Comparison,
                ));
                let boolean = self
                    .lowering_
                    .unit_graph()
                    .types
                    .fundamental_ref(FundamentalType::Bool)
                    .must();
                return self.materialize_comparison(
                    plan_values,
                    |op| self.scalar_comparison(op, plan_operand, &left, &right, boolean),
                    |value| {
                        self.initialize_from(
                            value,
                            value.get().facts.get().must().conversion.borrow(),
                            object,
                            binary.base_.location,
                        )
                    },
                );
            }
        }
        let constructor = facts.and_then(|facts| facts.entity.get_as::<FunctionEntity>());
        let facts = facts.must();
        let ty = facts.r#type.get().must();
        if facts.flags() & kImmediateValue != 0 {
            let mut source: Place = zeroed();
            let value = crate::compat::cpp_try!(self.immediate_result(expression));
            source.storage = Value::symbol(crate::compat::cpp_try!(
                self.lowering_.constant_temporary(value, location)
            ));
            let address = crate::compat::cpp_try!(self.address_of(&source));
            return self.copy_object(Some(ty), address, object, location);
        }
        let braced = if let Some(list) = expression.downcast::<BracedInitList>() {
            Some(list)
        } else if let Some(cast) = expression.downcast::<FunctionalCastExpr>() {
            functional_cast_list(cast)
        } else {
            None
        };
        if let Some(braced) = braced
            && ty.kind == TypeKind::Array
        {
            let mut array: Place = zeroed();
            array.storage = object;
            return self.aggregate_array_object(ty, &array, Some(braced), None, location);
        }
        let class = ClassOfRef(ty);
        let mut count = 0;
        let helper = if let Some(list) = braced {
            list.get()
                .base_
                .facts
                .get()
                .is_none_or(|facts| !facts.single_class_element())
                && constructor.is_none_or(|constructor| {
                    list.elements.is_empty() && constructor.implicit.get()
                })
                && class.is_some_and(IsAggregateClass)
                && crate::compat::cpp_try!(self.helper_shape(class.must(), Some(list), &mut count,))
        } else {
            false
        };
        if helper {
            let mut next = 0;
            crate::compat::cpp_try!(self.aggregate_helper_call(
                class.must(),
                count,
                object,
                (braced, &mut next),
                location,
                u32::from(ty.cv),
            ));
            return Ok(());
        }
        if let Some(list) = braced
            && list.elements.is_empty()
            && let Some(class) = class
            && (!class.empty.get() || self.declaring_.get())
            && IsAggregateClass(class)
            && constructor.is_none_or(|constructor| constructor.trivial.get())
            && ZeroedByValue(class, 0)
        {
            crate::compat::cpp_try!(self.zero_object(ty, object, location));
            return Ok(());
        }
        if let Some(lambda) = expression.downcast::<LambdaExpr>() {
            return self.closure_object(lambda, object, location);
        }
        if let Some(cast) = expression.downcast::<FunctionalCastExpr>() {
            let view = if let Some(list) = functional_cast_list(cast) {
                InitView::Braced(list)
            } else {
                InitView::Parenthesized(cast.get().arguments.as_nodes())
            };
            return self.construct_view(
                ty,
                object,
                Some(view),
                constructor,
                EntryVariant::Complete,
                location,
            );
        }
        if expression.kind == ExprKind::BracedInit {
            return self.construct_view(
                ty,
                object,
                Some(InitView::Assign(expression)),
                constructor,
                EntryVariant::Complete,
                location,
            );
        }
        if let Some(cast) = expression.downcast::<CastExpr>() {
            let operand = [cast.get().operand.get()];
            return self.construct_view(
                ty,
                object,
                Some(InitView::Parenthesized(&operand)),
                constructor,
                EntryVariant::Complete,
                location,
            );
        }
        if let Some(call) = expression.downcast::<CallExpr>()
            && facts.flags() & kIntrinsic != 0
        {
            let bytes = crate::compat::cpp_try!(self.intrinsic(call));
            let mut target: Place = zeroed();
            target.storage = object;
            return self.store(bytes.r#type, &bytes, &target);
        }
        if let Some(builtin) = expression.downcast::<BuiltinTraitExpr>()
            && (builtin.r#trait == GnuTrait::VaArg || builtin.r#trait == GnuTrait::BitCast)
        {
            let bytes = crate::compat::cpp_try!(self.builtin_trait_value(builtin));
            let mut target: Place = zeroed();
            target.storage = object;
            target.untyped = builtin.r#trait == GnuTrait::BitCast;
            return self.store(bytes.r#type, &bytes, &target);
        }
        if let Some(call) = expression.downcast::<CallExpr>()
            && call.get().callee.node().must().facts.is_null()
        {
            return self.construct_view(
                ty,
                object,
                Some(InitView::Parenthesized(call.get().arguments.as_nodes())),
                constructor,
                EntryVariant::Complete,
                location,
            );
        }
        self.construct_class_prvalue(expression, object, location, facts)
    }

    fn construct_class_prvalue(
        &self,
        expression: Node<'u, Expr>,
        object: Value,
        location: u32,
        facts: &'u crate::expression_facts_h::ExprFacts,
    ) -> Result<(), EmissionFailure> {
        if let Some(call) = expression.downcast::<CallExpr>() {
            crate::compat::cpp_try!(self.call(call, object));
            return Ok(());
        }
        if facts.flags() & kOperatorCall != 0 {
            crate::compat::cpp_try!(self.operator_call(expression, object));
            return Ok(());
        }
        if let Some(literal) = expression.downcast::<LiteralExpr>()
            && facts.flags() & kUserLiteral != 0
        {
            crate::compat::cpp_try!(self.literal(literal, object));
            return Ok(());
        }
        if let Some(choice) = expression.downcast::<ConditionalExpr>() {
            let then_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondobjThen));
            let else_block = crate::compat::cpp_try!(self.new_block(BlockKind::CondobjElse));
            let end = crate::compat::cpp_try!(self.new_block(BlockKind::CondobjEnd));
            crate::compat::cpp_try!(self.begin_guard_scope());
            let test = crate::compat::cpp_try!(self.truth(choice.get().condition.get().must()));
            crate::compat::cpp_try!(self.branch(&test, then_block, else_block));
            crate::compat::cpp_try!(self.place(then_block));
            let opened = self.regions_opened_.get();
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            crate::compat::cpp_try!(self.conditional_operand(
                choice.get().then_expr.get().must(),
                object,
                location,
            ));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            if !self.terminated_.get() {
                crate::compat::cpp_try!(self.jump(end));
            }
            crate::compat::cpp_try!(self.place(else_block));
            let reopened = self.tracked_.get().active
                && self.tracked_.get().construction
                && self.full_expression_.get()
                && !self.region_open_.get()
                && self.explicit_regions_.get() == 0
                && self.regions_opened_.get() != opened;
            if reopened {
                let entry = if self.eh_contexts_.is_empty() {
                    crate::compat::cpp_try!(self.unwind_entry(self.tracked_.get().floor))
                } else {
                    crate::compat::cpp_try!(self.region_landing(self.tracked_.get().floor))
                };
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, entry));
                self.region_open_.set(true);
                self.region_depth_.set(self.tracked_.get().floor);
                self.region_entry_.set(entry);
                self.reopened_construction_.set(true);
            }
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_add(1));
            crate::compat::cpp_try!(self.conditional_operand(
                choice.get().else_expr.get().must(),
                object,
                location,
            ));
            self.guarded_branches_
                .set(self.guarded_branches_.get().wrapping_sub(1));
            self.reopened_construction_.set(false);
            if !self.terminated_.get() {
                crate::compat::cpp_try!(self.jump(end));
            }
            crate::compat::cpp_try!(self.place(end));
            self.guard_scopes_
                .set(self.guard_scopes_.get().wrapping_sub(1));
            return Ok(());
        }
        if let Some(statement) = expression.downcast::<StatementExpr>() {
            crate::compat::cpp_try!(self.statement_expression(statement, object));
            return Ok(());
        }
        if let Some(binary) = expression.downcast::<BinaryExpr>()
            && binary.op == TokenKind::OP_COMMA
        {
            crate::compat::cpp_try!(self.discard(binary.get().left.get().must()));
            crate::compat::cpp_try!(self.materialize(
                binary.get().right.get().must(),
                object,
                location,
            ));
            return Ok(());
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            expression.location,
            c"a class prvalue outside the supported construction forms",
        ))
        .into())
    }

    pub fn conditional_operand(
        &self,
        operand_expr: Node<'u, Expr>,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let e = WithoutParentheses(operand_expr);
        if e.kind == ExprKind::Throw {
            return self.discard(operand_expr);
        }
        let listed = Self::list_object(operand_expr);
        let ty = e.get().facts.get().must().r#type.get().must();
        if let Some(listed) = listed
            && let Some(cls) = ClassOfRef(ty)
            && !listed.elements.is_empty()
        {
            if self.tracked_.get().active
                && self.full_expression_.get()
                && !self.region_open_.get()
                && self.explicit_regions_.get() == 0
            {
                crate::compat::cpp_try!(self.open_region(true, true));
            }
            let mut made: Place = zeroed();
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            made.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Argobj, storage)
            ));
            let address = crate::compat::cpp_try!(self.address_of(&made));
            crate::compat::cpp_try!(self.initializer_list_object(
                listed,
                address,
                Some(cls),
                None,
                false,
                location,
            ));
            crate::compat::cpp_try!(self.copy_object(Some(ty), made.storage, object, location));
            return Ok(());
        }
        self.initialize_from(
            operand_expr,
            e.get().facts.get().must().conversion.borrow(),
            object,
            location,
        )
    }
    #[inline(never)]
    pub fn temporary_object(
        &self,
        expr: Node<'u, Expr>,
        mut persistent: bool,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        let e = WithoutParentheses(expr);
        if e.kind == ExprKind::Binary
            && e.get().facts.get().must().flags()
                & (kRewrittenComparison | kUserConverted | kImmediateValue)
                == kRewrittenComparison
        {
            let replacement = e.get().facts.get().must().replacement().must();
            for i in 0..self.persistent_path_.len() {
                if self.persistent_path_.at(i) == e {
                    crate::compat::cpp_try!(self.persistent_path_.push(replacement));
                    break;
                }
            }
            return self.temporary_object(replacement, persistent, kind);
        }
        if let Some(selection) = e.downcast::<SelectionExpr>() {
            return self.temporary_object(selection.get().selected.node().must(), persistent, kind);
        }
        if let Some(binary) = e.downcast::<BinaryExpr>()
            && binary.op == TokenKind::OP_COMMA
            && e.get().facts.get().must().flags() & kOperatorCall == 0
        {
            let right = binary.get().right.get().must();
            for i in 0..self.persistent_path_.len() {
                if self.persistent_path_.at(i) == e {
                    crate::compat::cpp_try!(self.persistent_path_.push(WithoutParentheses(right)));
                    break;
                }
            }
            crate::compat::cpp_try!(self.discard(binary.get().left.get().must()));
            return self.temporary_object(right, persistent, kind);
        }
        let ty = e.get().facts.get().must().r#type.get().must();
        let mut extended = false;
        let mut i = 0;
        while i < self.persistent_path_.len() && !extended {
            extended = self.persistent_path_.at(i) == e;
            i += 1;
        }
        let scoped = extended && self.scope_extension_.get().is_some();
        persistent = persistent || (extended && !scoped);
        let destroyed = !persistent && Self::destroyed_temporary(ty);
        let branched = e.kind == ExprKind::Conditional;
        let made = e.get().facts.get().and_then(|facts| facts.entity.get());
        let zeroed = match made {
            None => true,
            Some(made) => {
                made.kind() == EntityKind::Function
                    && e.get()
                        .facts
                        .get()
                        .must()
                        .entity
                        .get_as::<FunctionEntity>()
                        .must()
                        .trivial
                        .get()
            }
        };
        if destroyed
            && branched
            && self.eager_pending_.get()
            && !self.region_open_.get()
            && self.declared_start_block_.get() == self.segment_block_.get()
            && self.cleanups_.len() <= self.region_floor()
        {
            self.segment_after_.set(self.declared_start_after_.get());
        }
        let staged = scoped
            && destroyed
            && !self.region_open_.get()
            && self.chain_empty()
            && self.full_expression_.get();
        if staged {
        } else if scoped
            && !destroyed
            && e.kind == ExprKind::Call
            && self.eager_pending_.get()
            && !self.region_open_.get()
            && !self.cleanups_.is_empty()
            && self.full_expression_.get()
            && !self.tracked_.get().active
            && self.explicit_regions_.get() == 0
            && self.guarded_branches_.get() == 0
        {
            crate::compat::cpp_try!(self.open_region(true, false));
        } else if if branched {
            destroyed
                && self.eager_pending_.get()
                && !self.region_open_.get()
                && self.guarded_branches_.get() == 0
                && self.reopened_choices_.get() == 0
        } else {
            destroyed
                || (!persistent
                    && self.eager_pending_.get()
                    && self.guarded_branches_.get() == 0
                    && self.reopened_choices_.get() == 0)
        } {
            crate::compat::cpp_try!(
                self.temporary_region(zeroed && e.kind == ExprKind::FunctionalCast, branched)
            );
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(self.temporary_storage(ty, persistent, kind));
        let object = crate::compat::cpp_try!(self.address_of(&place));
        if !persistent && !branched {
            crate::compat::cpp_try!(self.region_event());
        }
        let list = if extended || persistent {
            Self::list_object(expr)
        } else {
            None
        };
        if let Some(list) = list {
            crate::compat::cpp_try!(self.initializer_list_object(
                list,
                object,
                ClassOfRef(ty),
                if scoped {
                    self.scope_extension_.get()
                } else {
                    None
                },
                persistent,
                expr.location,
            ));
        } else if extended && IsSubaggregate(ty) {
            crate::compat::cpp_try!(self.materialize_extended(
                expr,
                object,
                if scoped {
                    self.scope_extension_.get()
                } else {
                    None
                },
                persistent,
                expr.location,
            ));
        } else {
            crate::compat::cpp_try!(self.materialize(expr, object, expr.location));
        }
        if destroyed {
            if crate::compat::cpp_try!(self.temporary_alive(object, ty, 0)) && scoped {
                self.extend_temporary(self.scope_extension_.get().must());
                let subobject = self
                    .extension_root_
                    .get()
                    .is_none_or(|root| WithoutParentheses(root) != e);
                if (staged || (branched && subobject))
                    && !self.region_open_.get()
                    && self.full_expression_.get()
                {
                    self.eager_pending_.set(false);
                    crate::compat::cpp_try!(self.open_region(false, true));
                }
            }
        } else if persistent {
            crate::compat::cpp_try!(self.persistent_alive(place.storage, ty));
        } else if list.is_none() {
            crate::compat::cpp_try!(self.temporary_done(
                (Self::list_object(expr).is_some() && self.persistent_path_.is_empty()) || scoped,
            ));
        }
        Ok(object)
    }
    pub fn array_temporary_cast(
        &self,
        expr: Node<'u, FunctionalCastExpr>,
        persistent: bool,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        self.array_temporary_list(
            expr.upcast(),
            expr.get().braced.get().must(),
            persistent,
            kind,
        )
    }
    pub fn array_temporary_list(
        &self,
        expr: Node<'u, Expr>,
        list: Node<'u, BracedInitList>,
        persistent: bool,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        let mut extended = false;
        let mut i = 0;
        while i < self.persistent_path_.len() && !extended {
            extended = self.persistent_path_.at(i) == expr;
            i += 1;
        }
        let scoped = extended && self.scope_extension_.get().is_some();
        self.array_temporary_type(
            expr,
            list,
            expr.get().facts.get().must().r#type.get().must(),
            persistent || (extended && !scoped),
            if scoped {
                self.scope_extension_.get()
            } else {
                None
            },
            kind,
        )
    }
    pub fn array_temporary_type(
        &self,
        expr: Node<'u, Expr>,
        list: Node<'u, BracedInitList>,
        ty: &'u Type,
        persistent: bool,
        owner: Option<GraphRef<'u, Entity>>,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        let destroyed = !persistent && Self::destroyed_temporary(ty);
        if destroyed
            || (!persistent
                && self.eager_pending_.get()
                && self.guarded_branches_.get() == 0
                && self.reopened_choices_.get() == 0)
        {
            crate::compat::cpp_try!(self.temporary_region(false, false));
        }
        let mut place: Place = zeroed();
        place.storage = crate::compat::cpp_try!(self.temporary_storage(ty, persistent, kind));
        if persistent {
            let path = AddressPath {
                root: AddressPathRoot::Storage,
                base: place.storage,
                first_step: self.path_steps_.len(),
            };
            crate::compat::cpp_try!(self.aggregate_array(
                ty,
                &path,
                Some(list.upcast()),
                expr.location,
            ));
            crate::compat::cpp_try!(self.persistent_alive(place.storage, ty));
            return self.address_of(&place);
        }
        let object = crate::compat::cpp_try!(self.address_of(&place));
        crate::compat::cpp_try!(self.region_event());
        let mut array: Place = zeroed();
        array.storage = object;
        crate::compat::cpp_try!(self.aggregate_array_object(
            ty,
            &array,
            Some(list),
            None,
            expr.location,
        ));
        if !destroyed {
            crate::compat::cpp_try!(self.temporary_done(false));
            return Ok(object);
        }
        if crate::compat::cpp_try!(self.temporary_alive(object, ty, 0))
            && let Some(owner) = owner
        {
            self.extend_temporary(owner);
        }
        Ok(object)
    }
    pub fn destroy_at(
        &self,
        ty: &'u Type,
        place: &Place,
        location: u32,
        guarded: bool,
    ) -> Result<(), EmissionFailure> {
        if ty.kind == TypeKind::Array {
            if guarded && crate::compat::cpp_try!(self.destructor_may_throw(ty)) {
                let mut count = 1u64;
                let mut element = ty;
                while element.kind == TypeKind::Array {
                    count = count.wrapping_mul(element.bound);
                    element = element.element_type().must();
                }
                return self.destroy_elements_guarded(
                    element,
                    &ArrayBase {
                        place: *place,
                        member: None,
                    },
                    count,
                    location,
                );
            }
            let element = ty.element_type().must();
            if element.kind != TypeKind::Array && ty.bound > 8 {
                let object = crate::compat::cpp_try!(self.address_of(place));
                return self.destroy_array_loop(element, object, ty.bound, location);
            }
            let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
            for i in (0..ty.bound).rev() {
                let object = crate::compat::cpp_try!(self.address_of(place));
                let element_address =
                    crate::compat::cpp_try!(self.element_address(object, i, size));
                crate::compat::cpp_try!(self.destroy(element, element_address, location, true));
            }
            return Ok(());
        }
        let object = crate::compat::cpp_try!(self.address_of(place));
        self.destroy(ty, object, location, false)
    }
    #[inline(never)]
    pub(in super::super) fn destroy_local(
        &self,
        cleanup: &Cleanup<'u>,
        below: u32,
        unwinding: bool,
    ) -> Result<(), EmissionFailure> {
        if cleanup.restores_stack {
            let pointer = self.program_.pointer_type();
            let mut restore =
                super::super::lowir_builder_cpp::make_instruction(Opcode::StackRestore, pointer);
            restore.ops[0] = cleanup.storage;
            crate::compat::cpp_try!(self.emit(&restore));
            return Ok(());
        }
        if cleanup.aborts_guard {
            return self
                .guard_call(GuardCall::Abort, cleanup.storage.index)
                .map(|_| ());
        }
        let restore = {
            let saved = self.destroying_.get();
            self.destroying_.set(true);
            Restore {
                flag: &self.destroying_,
                saved,
            }
        };
        // Rust typed failures replace C++ exceptions. Collect the body's Result so
        // the source local Restore destructor's flag restoration runs on every exit.
        let result = (|| -> Result<(), EmissionFailure> {
            let ty = cleanup.object_type();
            let entity = Self::object_class(ty);
            if !cleanup.temporary
                && let Some(entity) = entity
                && let Some(destructor) = entity.destructor.get()
                && cleanup.variable.is_some_and(|variable| {
                    Self::object_class(variable.get().r#type.get().must())
                        .is_some_and(|class| ptr::eq(class, entity))
                })
            {
                crate::compat::cpp_try!(self.lowering_.demand_destruction(destructor));
            }
            let mut place: Place = zeroed();
            place.storage = cleanup.storage;
            let callback = if cleanup.scope_cleanup {
                cleanup
                    .variable
                    .and_then(|variable| variable.downcast::<VariableEntity>())
                    .and_then(|variable| {
                        self.lowering_
                            .unit_graph()
                            .scope_cleanup_ref(ptr::from_ref(variable.get()))
                    })
            } else {
                None
            };
            let mut done = kNoId;
            let terminates = unwinding
                && below == kNoId
                && cleanup.deallocator.is_none()
                && if let Some(callback) = callback {
                    crate::compat::cpp_try!(self.call_may_throw(Some(callback)))
                } else {
                    crate::compat::cpp_try!(self.destructor_may_throw(ty))
                };
            let guard = if terminates {
                crate::compat::cpp_try!(self.cleanup_terminate(self.lexical_placing_.get()))
            } else {
                kNoId
            };
            let region = below != kNoId || terminates;
            if region {
                crate::compat::cpp_try!(
                    self.emit_marker(Opcode::EhTry, if terminates { guard } else { below })
                );
            }
            let segment = self.region_segment_.get();
            if cleanup.guarded {
                let u8 = IrType::scalar(IrKind::U8);
                let mut flag: Place = zeroed();
                flag.storage = Value::slot(cleanup.flag);
                let destroy_block =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ConditionalTemporaryDestroy));
                done = crate::compat::cpp_try!(self.new_block(BlockKind::ConditionalTemporaryDone));
                self.region_segment_
                    .set(segment && !self.tracked_.get().active);
                let have = crate::compat::cpp_try!(self.load(u8, &flag));
                crate::compat::cpp_try!(self.branch(&have, destroy_block, done));
                crate::compat::cpp_try!(self.place(destroy_block));
                let zero = crate::compat::cpp_try!(self.integer(u8, 0));
                crate::compat::cpp_try!(self.store(u8, &zero, &flag));
            }
            if let Some(callback) = callback {
                let base = self.arguments_.len();
                let mut signature = kNoId;
                let callee = crate::compat::cpp_try!(self.member_callee(
                    callback,
                    Value::none(),
                    false,
                    &mut signature,
                ));
                if crate::compat::cpp_try!(self.lowering_.indirect_result_function(callback)) {
                    let mut result: Place = zeroed();
                    let storage = crate::compat::cpp_try!(
                        self.lowering_.storage_type(
                            callback
                                .base
                                .r#type
                                .get()
                                .must()
                                .canonical_type()
                                .element_type()
                                .must(),
                        )
                    );
                    result.storage = Value::slot(crate::compat::cpp_try!(
                        self.generated_slot(SlotKind::Tmpobj, storage)
                    ));
                    let address = crate::compat::cpp_try!(self.address_of(&result));
                    crate::compat::cpp_try!(self.arguments_.push(address));
                }
                let address = crate::compat::cpp_try!(self.address_of(&place));
                crate::compat::cpp_try!(self.arguments_.push(address));
                let throws = crate::compat::cpp_try!(self.call_may_throw(Some(callback)));
                let result = crate::compat::cpp_try!(self.result_type_function(callback));
                crate::compat::cpp_try!(
                    self.emit_call(result, callee, base, signature, throws, false)
                );
            } else if cleanup.deallocator.is_some() {
                let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, 0));
                let size = crate::compat::cpp_try!(self.integer(IrType::scalar(IrKind::I64), size));
                let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, 0));
                crate::compat::cpp_try!(self.free_storage(
                    cleanup.deallocator,
                    cleanup.storage,
                    &size,
                    0,
                    cleanup.saved_elements,
                    alignment,
                ));
            } else if cleanup.counted {
                let mut element = ty;
                while element.kind == TypeKind::Array {
                    element = element.element_type().must();
                }
                let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
                let i64 = IrType::scalar(IrKind::I64);
                let mut count: Place = zeroed();
                count.storage = Value::slot(cleanup.flag);
                let test =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionArrayCleanup));
                let body = crate::compat::cpp_try!(
                    self.new_block(BlockKind::ConstructionArrayCleanupBody)
                );
                let end =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionArrayCleanupEnd));
                crate::compat::cpp_try!(self.jump(test));
                crate::compat::cpp_try!(self.place(test));
                let made = crate::compat::cpp_try!(self.load(i64, &count));
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                let nonzero =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &made, &zero));
                crate::compat::cpp_try!(self.branch(&nonzero, body, end));
                crate::compat::cpp_try!(self.place(body));
                let one = crate::compat::cpp_try!(self.integer(i64, 1));
                let last = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &made, &one, 0));
                crate::compat::cpp_try!(self.store(i64, &last, &count));
                let offset = if size != 1 {
                    let scale = crate::compat::cpp_try!(self.integer(i64, size));
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &last, &scale, 0))
                } else {
                    last
                };
                let base = crate::compat::cpp_try!(self.address_of(&place));
                let object = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                    base,
                    &offset,
                ))
                .value;
                crate::compat::cpp_try!(self.destroy(element, object, 0, false));
                crate::compat::cpp_try!(self.jump(test));
                crate::compat::cpp_try!(self.place(end));
            } else if cleanup.saved_elements != 0 && cleanup.storage.is(ValueKind::Slot) {
                let base = crate::compat::cpp_try!(self.address_of(&place));
                let element = ty.element_type().must();
                let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
                let i64 = IrType::scalar(IrKind::I64);
                for i in (0..ty.bound).rev() {
                    let offset = crate::compat::cpp_try!(self.integer(i64, i.wrapping_mul(size)));
                    let object = crate::compat::cpp_try!(self.index(
                        IrType::scalar(IrKind::I8),
                        super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                        base,
                        &offset,
                    ))
                    .value;
                    crate::compat::cpp_try!(self.destroy(element, object, 0, false));
                }
            } else if cleanup.saved_elements != 0 {
                for i in (0..ty.bound).rev() {
                    let object = self
                        .element_values_
                        .at((cleanup.saved_elements as u64)
                            .wrapping_sub(1)
                            .wrapping_add(i) as usize);
                    let element = ty.element_type().must();
                    crate::compat::cpp_try!(self.destroy(element, object, 0, false));
                }
            } else {
                crate::compat::cpp_try!(self.destroy_at(ty, &place, 0, !unwinding));
            }
            if region && done == kNoId {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            }
            if done != kNoId {
                crate::compat::cpp_try!(self.jump(done));
                crate::compat::cpp_try!(self.place(done));
                if region {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                }
                self.region_segment_.set(segment);
            }
            Ok(())
        })();
        drop(restore);
        result
    }
    #[inline(never)]
    pub fn subobject_address(
        &self,
        base: Option<&'u BaseClass>,
        member: Option<&'u DataMember>,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        if let Some(base) = base {
            let offset = crate::compat::cpp_try!(
                self.integer(IrType::scalar(IrKind::I64), base.offset.get())
            );
            return Ok(crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                super::super::ir_symbol_model_h::IPK_NONE.0,
                object,
                &offset,
            ))
            .value);
        }
        let variable = member
            .must()
            .variable
            .handle()
            .must()
            .downcast::<VariableEntity>()
            .must();
        let offset = crate::compat::cpp_try!(self.this_member_offset(variable.get(), location));
        let address = crate::compat::cpp_try!(self.field_address(object, offset));
        if Self::union_member(Some(variable)) {
            crate::compat::cpp_try!(self.mark_untyped(address));
        }
        Ok(address)
    }
    pub fn this_holder_offset(
        &self,
        member: &'u VariableEntity,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        let mut anonymous = 0;
        crate::compat::cpp_try!(self.lowering_.member_holder(
            member,
            Some(self.function_owner_class()),
            &mut anonymous,
            location,
        ));
        Ok(anonymous)
    }
    pub fn this_member_offset(
        &self,
        member: &'u VariableEntity,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        let holder = crate::compat::cpp_try!(self.this_holder_offset(member, location));
        let offset = crate::compat::cpp_try!(self.lowering_.member_offset(member, location));
        Ok(holder.wrapping_add(offset))
    }
    #[inline(never)]
    pub fn value_initialize(
        &self,
        ty: &'u Type,
        object: Value,
        constructor: Option<&'u FunctionEntity>,
        variant: EntryVariant,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if let Some(constructor) = constructor
            && UserProvided(constructor)
        {
            crate::compat::cpp_try!(self.call_special(
                constructor,
                variant,
                object,
                &[],
                location,
                false,
            ));
            return Ok(());
        }
        crate::compat::cpp_try!(self.zero_object(ty, object, location));
        if let Some(constructor) = constructor
            && !constructor.trivial.get()
        {
            crate::compat::cpp_try!(self.call_special(
                constructor,
                variant,
                object,
                &[],
                location,
                false,
            ));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn zero_object(
        &self,
        ty: &'u Type,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let entity = if ty.kind == TypeKind::Array {
            None
        } else {
            ClassOfRef(ty)
        };
        let mut alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location));
        let data_only = entity.is_some() && self.zero_data_only_.get();
        if data_only {
            let entity = entity.must();
            size = entity.nvsize.get();
            alignment = NonVirtualAlignment(entity);
        }
        self.zero_data_only_.set(false);
        if entity.is_some_and(|entity| entity.empty.get()) && self.overlapping_empty_.get() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.zero_bytes(object, size, alignment));
        crate::compat::cpp_try!(self.null_data_member_pointers(ty, object, 0, !data_only));
        Ok(())
    }
    #[inline(never)]
    pub fn null_data_member_pointers(
        &self,
        mut ty: &'u Type,
        object: Value,
        offset: u64,
        complete: bool,
    ) -> Result<(), EmissionFailure> {
        if !crate::compat::cpp_try!(self.lowering_.holds_data_member_pointer(Some(ty))) {
            return Ok(());
        }
        ty = ty.canonical_type();
        let i64 = IrType::scalar(IrKind::I64);
        let i8 = IrType::scalar(IrKind::I8);
        let at = |owner: &Self, bytes: u64| -> Result<Value, EmissionFailure> {
            if bytes == 0 {
                Ok(object)
            } else {
                let bytes = crate::compat::cpp_try!(owner.integer(i64, bytes));
                Ok(crate::compat::cpp_try!(owner.index(
                    i8,
                    super::super::ir_symbol_model_h::IPK_NONE.0,
                    object,
                    &bytes,
                ))
                .value)
            }
        };
        if ty.kind == TypeKind::Array {
            let element = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
            if ty.bound <= 4 {
                for i in 0..ty.bound {
                    crate::compat::cpp_try!(self.null_data_member_pointers(
                        element,
                        object,
                        offset.wrapping_add(i.wrapping_mul(size)),
                        true,
                    ));
                }
                return Ok(());
            }
            let elements = RValue {
                value: crate::compat::cpp_try!(at(self, offset)),
                r#type: self.program_.pointer_type(),
            };
            let count = crate::compat::cpp_try!(self.constant_value(i64, ty.bound));
            crate::compat::cpp_try!(
                self.null_member_pointer_elements(&elements, element, &count, 0,)
            );
            return Ok(());
        }
        if ty.unqualified_type().kind == TypeKind::MemberPointer {
            let mut place: Place = zeroed();
            place.storage = crate::compat::cpp_try!(at(self, offset));
            let word = super::super::member_pointer_representation_cpp::AbiWordType(
                self.program_.target(),
            );
            let value = crate::compat::cpp_try!(
                self.integer(word, ProgramLowering::null_data_member() as u64)
            );
            crate::compat::cpp_try!(self.store(word, &value, &place));
            return Ok(());
        }
        let cls = ClassOfRef(ty).must();
        crate::compat::cpp_try!(self.lowering_.size_of(ty, 0));
        let mut edge = cls.bases.get();
        while let Some(base) = edge {
            if !base.is_virtual.get() {
                let ty = base.entity().r#type.get().must();
                let offset = offset.wrapping_add(base.offset.get());
                crate::compat::cpp_try!(self.null_data_member_pointers(ty, object, offset, false));
            }
            edge = base.next.get();
        }
        let mut member = cls.members.get();
        while let Some(entry) = member {
            if !entry.bit_field.get()
                && !entry
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .is_reference()
            {
                let ty = entry.variable.get().must().r#type.get().must();
                let offset = offset.wrapping_add(entry.offset.get() / 8);
                crate::compat::cpp_try!(self.null_data_member_pointers(ty, object, offset, true));
            }
            if cls.key.get() == TokenKind::KW_UNION {
                break;
            }
            member = entry.next.get();
        }
        if complete {
            for vbase in VirtualBaseView(cls) {
                let edge = vbase.base_record();
                crate::compat::cpp_try!(self.null_data_member_pointers(
                    edge.entity().r#type.get().must(),
                    object,
                    offset.wrapping_add(edge.offset.get()),
                    false,
                ));
            }
        }
        Ok(())
    }
}
