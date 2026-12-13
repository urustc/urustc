use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn rvalue(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let e = WithoutParentheses(expr);
        crate::compat::cpp_try!(self.check_stack(e.location));
        if e.kind == ExprKind::Selection {
            return self.rvalue(
                e.cast::<super::super::ast_expressions_h::SelectionExpr>()
                    .get()
                    .selected
                    .node()
                    .must(),
            );
        }
        let _debug = crate::compat::cpp_try!(DebugScope::new(self, e.location));
        let Some(facts) = e.get().facts.get() else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"an expression without semantic facts",
            ))
            .into());
        };
        let Some(ty) = facts.r#type.get() else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"an expression without semantic facts",
            ))
            .into());
        };
        if facts.flags() & super::super::expression_facts_h::kImmediateValue != 0 {
            return self.immediate_rvalue(e);
        }
        if e.kind == ExprKind::Binary
            && facts.flags()
                & (super::super::expression_facts_h::kRewrittenComparison
                    | kUserConverted
                    | super::super::expression_facts_h::kImmediateValue)
                == super::super::expression_facts_h::kRewrittenComparison
        {
            return self.rvalue(facts.replacement().must());
        }
        if facts.flags() & kUserConverted != 0 {
            return self.converted_operand(e);
        }
        if facts.flags() & (kFolded | kStaticConstant) != 0 && e.kind == ExprKind::Member {
            crate::compat::cpp_try!(self.member_object(e.cast()));
        }
        if facts.flags() & kFolded != 0 {
            let mut probe = RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            };
            if crate::compat::cpp_try!(self.defer_constant_probe(e, &mut probe)) {
                return Ok(probe);
            }
            if facts.flags() & super::super::expression_facts_h::kWideFolded != 0 {
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                let enumerator = facts.entity.handle().must().cast::<EnumeratorEntity>();
                return Ok(crate::compat::cpp_try!(self.integer_bits(
                    storage,
                    &Literal {
                        low: facts.value(),
                        high:
                            super::super::entity_records_h::wide_enumerator_high(enumerator).must(),
                    },
                )));
            }
            // Folded value-initialization needs the zero of the source type.
            return if ty.unqualified_type().kind == SK::MemberPointer
                || super::super::conversions_h::IsFloating(ty)
            {
                self.zero_value(ty)
            } else {
                self.integer_semantic(ty, facts.value())
            };
        }
        if facts.flags() & kStaticConstant != 0 {
            return self.integer_semantic(ty, facts.value());
        }
        let constant = if facts.category() != ValueCategory::PRValue
            && (e.kind == ExprKind::Id || e.kind == ExprKind::Member)
        {
            facts.entity.get_as::<VariableEntity>()
        } else {
            None
        };
        if let Some(constant) = constant {
            if constant.c_stack_pointer().get() {
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                return self.stack_pointer_value(storage);
            }
            if !constant.member.get()
                && !constant.base.r#type.get().must().is_reference()
                && constant.constant.get() == ConstantState::Value
                && ty.cv & kVolatile == 0
            {
                if e.kind == ExprKind::Member {
                    crate::compat::cpp_try!(self.member_object(e.cast()));
                }
                return self.integer_semantic(ty, constant.value.get().bits);
            }
            if constant.is_constexpr.get()
                && constant.constant.get() == ConstantState::Object
                && super::super::integral_arithmetic_h::IsWideIntegral(ty)
                && ty.cv & kVolatile == 0
            {
                let mut value: RValue = crate::compat::zeroed::zeroed();
                let evaluated = crate::compat::cpp_try!(
                    self.lowering_
                        .evaluated_value(constant)
                        .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
                );
                if let Some(evaluated) = evaluated
                    && crate::compat::cpp_try!(self.constant_rvalue(
                        &evaluated.to_draft(),
                        ty,
                        &mut value,
                        e.location,
                    ))
                {
                    if e.kind == ExprKind::Member {
                        crate::compat::cpp_try!(self.member_object(e.cast()));
                    }
                    return Ok(value);
                }
            }
        }
        if facts.flags() & kOperatorCall != 0
            && facts.category() == ValueCategory::PRValue
            && e.kind != ExprKind::Call
        {
            return self.operator_call(e, Value::none());
        }
        if facts.flags() & kBitField != 0
            && facts.category() != ValueCategory::PRValue
            && e.kind != ExprKind::Conditional
        {
            return self.bit_field_value(e);
        }
        if let Some(subscript) = e.downcast::<SubscriptExpr>() {
            if facts.category() == ValueCategory::PRValue {
                return self.vector_lane_value(subscript);
            }
            let mut direct = RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            };
            if facts.flags() & kOperatorCall == 0
                && WithoutParentheses(subscript.get().base.get().must())
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .kind
                    == SK::Vector
                && self.direct_vector_lane(subscript, &mut direct)?
            {
                return Ok(direct);
            }
        }
        if let Some(list) = e.downcast::<BracedInitList>()
            && super::super::aggregates_h::LaneList(ty, Some(list))
        {
            return self.vector_list(ty, list);
        }
        if facts.category() != ValueCategory::PRValue {
            if ty.kind == SK::Array || ty.kind == SK::Function {
                let value = crate::compat::cpp_try!(self.address(e));
                return Ok(RValue {
                    value,
                    r#type: self.program_.pointer_type(),
                });
            }
            if e.kind == ExprKind::Conditional {
                return self.conditional_value(e.cast());
            }
            let named = if e.kind == ExprKind::Id || e.kind == ExprKind::Member {
                facts.entity.get_as::<VariableEntity>()
            } else {
                None
            };
            let static_member = named.is_some_and(|named| {
                !named.member.get()
                    && named
                        .base
                        .owner
                        .get()
                        .is_some_and(|owner| owner.kind == ScopeKind::Class)
            });
            let evaluated = if let Some(named) = named
                && named.is_constexpr.get()
                && !named.base.r#type.get().must().is_reference()
                && ty.cv & kVolatile == 0
                && (e.kind == ExprKind::Id || static_member)
            {
                crate::compat::cpp_try!(
                    self.lowering_
                        .evaluated_value(named)
                        .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
                )
            } else {
                None
            };
            let Some(evaluated) = evaluated else {
                return self.load_glvalue(e);
            };
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            if evaluated.kind() == ConstKind::Pointer
                && (evaluated.root() == RootKind::Null || storage.is_pointer())
            {
                let mut pointer = RValue {
                    r#type: self.program_.pointer_type(),
                    value: Value::none(),
                };
                if evaluated.root() == RootKind::Null
                    || crate::compat::cpp_try!(self.constant_address(
                        &evaluated.to_draft(),
                        &mut pointer.value,
                        e.location,
                    ))
                {
                    if e.kind == ExprKind::Member {
                        crate::compat::cpp_try!(self.member_object(e.cast()));
                    }
                    if evaluated.root() == RootKind::Null {
                        return Ok(crate::compat::cpp_try!(self.integer(storage, 0)));
                    }
                    let mut designated: Place = crate::compat::zeroed::zeroed();
                    designated.storage = pointer.value;
                    pointer.value = crate::compat::cpp_try!(self.address_of(&designated));
                    return Ok(pointer);
                }
            }
            let named = named.must();
            let enclosing_scalar =
                !named.is_static.get()
                    && !named.is_thread_local().get()
                    && !named.is_extern.get()
                    && named.base.owner.get().is_some_and(|o| {
                        o.kind == ScopeKind::Block || o.kind == ScopeKind::Function
                    })
                    && self.local_index_.find(ptr::from_ref(named).cast()) == PointerMap::kMissing;
            if (static_member || enclosing_scalar)
                && evaluated.kind() == ConstKind::Floating
                && storage.is_float()
            {
                if e.kind == ExprKind::Member {
                    crate::compat::cpp_try!(self.member_object(e.cast()));
                }
                let bits =
                    crate::compat::cpp_try!(super::super::lowir_literals_cpp::float_literal(
                        storage.kind(),
                        evaluated.floating().value,
                    ));
                return Ok(crate::compat::cpp_try!(self.floating(storage, &bits)));
            }
            if (static_member || enclosing_scalar) && evaluated.kind() == ConstKind::MemberPointer {
                if e.kind == ExprKind::Member {
                    crate::compat::cpp_try!(self.member_object(e.cast()));
                }
                return self.member_pointer_constant(&evaluated.to_draft(), e.location);
            }
            return self.load_glvalue(e);
        }
        match e.kind {
            ExprKind::Literal => self.literal(e.cast(), Value::none()),
            ExprKind::LabelAddress => {
                let symbol = crate::compat::cpp_try!(self.lowering_.code_label(e.cast()));
                Ok(RValue {
                    value: Value::symbol(symbol),
                    r#type: self.program_.pointer_type(),
                })
            }
            ExprKind::KeywordLiteral => self.keyword_literal(e.cast()),
            ExprKind::Assign => self.assignment_rvalue(e),
            ExprKind::Binary => self.binary_expression(e.cast()),
            ExprKind::Unary => self.unary_expression(e.cast()),
            ExprKind::Postfix => self.postfix_increment(e.cast()),
            ExprKind::Conditional => self.conditional_value(e.cast()),
            ExprKind::Coroutine => {
                let resume = crate::compat::cpp_try!(self.lower_coroutine_await(e));
                self.rvalue(resume)
            }
            ExprKind::Throw => {
                crate::compat::cpp_try!(self.throw_expression(e.cast()));
                Ok(crate::compat::zeroed::zeroed())
            }
            ExprKind::Statement => self.statement_expression(e.cast(), Value::none()),
            ExprKind::Call => {
                let call = e.cast::<CallExpr>();
                if facts.flags() & kIntrinsic != 0 {
                    return self.intrinsic(call);
                }
                if call.get().callee.get().must().facts.is_null() && call.arguments.len() == 1 {
                    return self.cast(e, call.get().arguments.get(0).must().get().must());
                }
                self.call(call, Value::none())
            }
            ExprKind::Cast => self.cast(e, e.cast::<CastExpr>().get().operand.get().must()),
            ExprKind::FunctionalCast => self.functional_cast_rvalue(e, ty),
            ExprKind::BracedInit => {
                let list = e.cast::<BracedInitList>();
                if super::super::aggregates_h::LaneList(ty, Some(list)) {
                    return self.vector_list(ty, list);
                }
                if list.elements.is_empty() {
                    return self.zero_value(ty);
                }
                let value = crate::compat::cpp_try!(self.operand(
                    list.get().elements.get(0).must().get().must(),
                    ConversionContext::Initialization,
                ));
                self.fit(&value, ty)
            }
            ExprKind::Sizeof | ExprKind::SizeofPack | ExprKind::TypeTrait => self.size_query(e),
            ExprKind::Concept | ExprKind::Requires => self.integer_semantic(ty, facts.value()),
            ExprKind::BuiltinTrait => self.builtin_trait_value(e.cast()),
            ExprKind::Id => self.identifier_rvalue(e, facts),
            ExprKind::New => self.allocation(e.cast()),
            ExprKind::Delete => self.deletion(e.cast()),
            _ => Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"an expression outside the procedural lowering slice",
            ))
            .into()),
        }
    }

    fn identifier_rvalue(
        &self,
        e: Node<'u, Expr>,
        facts: &'u crate::expression_facts_h::ExprFacts,
    ) -> Result<RValue, EmissionFailure> {
        let constant = facts.entity.get_as::<EnumeratorEntity>();
        if let Some(constant) = constant
            && let Some(argument) = constant.argument.get()
            && argument.element_type().must().kind == SK::MemberPointer
        {
            let value = ArgumentPointer(argument);
            return self.member_pointer_constant(&value, e.location);
        }
        let mut pointer = RValue {
            r#type: self.program_.pointer_type(),
            value: Value::none(),
        };
        let Some(argument) = constant.and_then(|c| c.argument.get()) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"a name without an address constant",
            ))
            .into());
        };
        let value = ArgumentPointer(argument);
        if !crate::compat::cpp_try!(self.constant_address(&value, &mut pointer.value, e.location,))
        {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"a name without an address constant",
            ))
            .into());
        }
        let mut designated: Place = crate::compat::zeroed::zeroed();
        designated.storage = pointer.value;
        pointer.value = crate::compat::cpp_try!(self.address_of(&designated));
        Ok(pointer)
    }

    fn functional_cast_rvalue(
        &self,
        e: Node<'u, Expr>,
        ty: &'u SemanticType,
    ) -> Result<RValue, EmissionFailure> {
        let functional = e.cast::<FunctionalCastExpr>();
        if let Some(list) = functional.get().braced.get() {
            if ty.kind == SK::Array {
                let value = crate::compat::cpp_try!(self.array_temporary_cast(
                    functional,
                    false,
                    super::super::lowir_local_kinds_h::SlotKind::Arraytmp,
                ));
                return Ok(RValue {
                    value,
                    r#type: self.program_.pointer_type(),
                });
            }
            if super::super::aggregates_h::LaneList(ty, Some(list)) {
                return self.vector_list(ty, list);
            }
            if list.elements.is_empty() {
                return self.zero_value(ty);
            }
            let value = crate::compat::cpp_try!(self.operand(
                list.get().elements.get(0).must().get().must(),
                ConversionContext::Cast,
            ));
            return self.fit(&value, ty);
        }
        if functional.arguments.len() == 1 {
            return self.cast(e, functional.get().arguments.get(0).must().get().must());
        }
        self.zero_value(ty)
    }

    fn assignment_rvalue(&self, e: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let assigned = e.cast::<BinaryExpr>();
        if WithoutParentheses(assigned.get().left.get().must())
            .get()
            .facts
            .get()
            .must()
            .flags()
            & kBitField
            != 0
        {
            return self.bit_field_assignment(assigned);
        }
        let place = if assigned.op == TokenKind::OP_ASS {
            crate::compat::cpp_try!(self.assignment(assigned))
        } else {
            crate::compat::cpp_try!(self.compound_assignment(assigned))
        };
        Ok(place.known)
    }
    #[inline(never)]
    pub fn operand(
        &self,
        expr: Node<'u, Expr>,
        context: ConversionContext,
    ) -> Result<RValue, EmissionFailure> {
        let conversion = WithoutParentheses(expr)
            .get()
            .facts
            .get()
            .must()
            .conversion
            .borrow();
        if Self::conversion_function(conversion) {
            return self.converted_value(expr, conversion.must(), context);
        }
        let mut member: RValue = crate::compat::zeroed::zeroed();
        if crate::compat::cpp_try!(self.member_conversion_operand(expr, conversion, &mut member)) {
            return Ok(member);
        }
        let value = crate::compat::cpp_try!(self.rvalue(expr));
        self.apply_conversion(expr, &value, context)
    }
    pub fn apply_conversion(
        &self,
        expr: Node<'u, Expr>,
        value: &RValue,
        context: ConversionContext,
    ) -> Result<RValue, EmissionFailure> {
        self.apply_converted(
            expr,
            WithoutParentheses(expr)
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow(),
            value,
            context,
        )
    }
    pub fn apply_converted(
        &self,
        expr: Node<'u, Expr>,
        mut conversion: Option<&'u Conversion>,
        value: &RValue,
        context: ConversionContext,
    ) -> Result<RValue, EmissionFailure> {
        let facts = WithoutParentheses(expr).get().facts.get().must();
        if let Some(c) = conversion
            && !c.constructor.is_null()
        {
            conversion = c.argument.borrow();
        }
        let Some(conversion) = conversion else {
            return Ok(*value);
        };
        if conversion.form == ConversionForm::Reference {
            return Ok(*value);
        }
        let Some(result) = conversion.result.borrow() else {
            return Ok(*value);
        };
        let from = crate::compat::cpp_try!(DecayedType(
            &self.lowering_.unit_graph().types,
            facts.r#type.get().must(),
        ));
        if conversion.second == ValueConversion::NullPointer
            && result.unqualified_type().kind == SK::MemberPointer
        {
            return self.zero_value(result);
        }
        if conversion.second == ValueConversion::NullPointer && !IsNullptrType(from) {
            let mut bits = 0;
            if self.is_integer_literal(value, &mut bits) {
                return Ok(crate::compat::cpp_try!(
                    self.integer(self.program_.pointer_type(), 0)
                ));
            }
        }
        if conversion.second == ValueConversion::MemberToDerived {
            let adjustment =
                crate::compat::cpp_try!(self.member_adjustment(from, result, expr.location));
            return self.member_pointer_converted(value, adjustment);
        }
        if conversion.second == ValueConversion::DerivedToBase
            && IsPointerType(from)
            && IsPointerType(result)
            && context != ConversionContext::Cast
        {
            return self.pointer_to_base(
                value,
                from.element_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                result
                    .unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                expr.location,
                NonNullPointer(expr),
                !IsConditional(expr),
            );
        }
        self.convert(value, from, result, context, IsLiteralExpression(expr))
    }
    #[inline(never)]
    pub fn glvalue(&self, expr: Node<'u, Expr>) -> Result<Place, EmissionFailure> {
        let e = WithoutParentheses(expr);
        crate::compat::cpp_try!(self.check_stack(e.location));
        let _debug = crate::compat::cpp_try!(DebugScope::new(self, e.location));
        let Some(facts) = e.get().facts.get() else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                e.location,
                c"an expression without semantic facts",
            ))
            .into());
        };
        let mut place: Place = crate::compat::zeroed::zeroed();
        if facts.flags() & super::super::expression_facts_h::kImmediateValue != 0 {
            let value = crate::compat::cpp_try!(self.immediate_result(e)).must();
            if !crate::compat::cpp_try!(self.constant_address(
                &value.to_draft(),
                &mut place.storage,
                e.location,
            )) {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    e.location,
                    c"an immediate reference without a constant address",
                ))
                .into());
            }
            Self::qualify(&mut place, facts.r#type.get().must());
            return Ok(place);
        }
        if facts.non_odr_value()
            && let Some(variable) = facts
                .entity
                .handle()
                .and_then(|ent| ent.downcast::<VariableEntity>())
        {
            if e.kind == ExprKind::Member {
                crate::compat::cpp_try!(self.member_object(e.cast()));
            }
            return self.non_odr_place(variable, facts.r#type.get().must(), e.location);
        }
        if e.kind == ExprKind::Binary
            && facts.flags()
                & (super::super::expression_facts_h::kRewrittenComparison
                    | kUserConverted
                    | super::super::expression_facts_h::kImmediateValue)
                == super::super::expression_facts_h::kRewrittenComparison
        {
            return self.glvalue(facts.replacement().must());
        }
        if facts.flags() & kUserConverted != 0 {
            place.storage = crate::compat::cpp_try!(self.call_conversion(
                e,
                facts.original().must(),
                facts.entity.get_as::<FunctionEntity>().must(),
                Value::none(),
            ))
            .value;
            Self::qualify(&mut place, facts.r#type.get().must());
            return Ok(place);
        }
        if facts.flags() & kOperatorCall != 0 && e.kind != ExprKind::Call {
            place.storage = crate::compat::cpp_try!(self.operator_call(e, Value::none())).value;
            Self::qualify(&mut place, facts.r#type.get().must());
            return Ok(place);
        }
        match e.kind {
            ExprKind::Id => {
                if facts.flags() & kImplicitThis != 0
                    && let Some(member) = facts
                        .entity
                        .handle()
                        .and_then(|ent| ent.downcast::<VariableEntity>())
                    && member.member.get()
                {
                    let mut object = crate::compat::cpp_try!(self.object_pointer(e.location));
                    if self.closure_this_.get() {
                        let zero =
                            crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I64), 0));
                        object = crate::compat::cpp_try!(self.index(
                            Type::scalar(TypeKind::I8),
                            0,
                            object,
                            &zero,
                        ))
                        .value;
                    }
                    let mut from = self.object_class_current();
                    let naming = crate::compat::cpp_try!(self.lowering_.member_naming_class(e));
                    if let Some(naming) = naming {
                        object = crate::compat::cpp_try!(self.to_base(
                            object,
                            from.must(),
                            naming,
                            e.location,
                            BaseAccess::Table,
                        ));
                        from = Some(naming);
                    }
                    return self.member_place(
                        object,
                        from,
                        member,
                        facts.r#type.get().must(),
                        e.location,
                        BaseAccess::Table,
                    );
                }
                return self.variable_place(facts.entity.handle(), facts.r#type.get(), e.location);
            }
            ExprKind::KeywordLiteral => (),
            ExprKind::Literal => {
                if facts.flags() & kUserLiteral != 0 {
                    place.storage =
                        crate::compat::cpp_try!(self.literal(e.cast(), Value::none())).value;
                    Self::qualify(&mut place, facts.r#type.get().must());
                    return Ok(place);
                }
                place.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.string_literal(e.cast(), None)
                ));
                return Ok(place);
            }
            ExprKind::Coroutine => {
                let resume = crate::compat::cpp_try!(self.lower_coroutine_await(e));
                return self.glvalue(resume);
            }
            ExprKind::Unary => {
                let unary = e.cast::<UnaryExpr>();
                if unary.op == TokenKind::OP_INC || unary.op == TokenKind::OP_DEC {
                    return self.prefix_increment(unary);
                }
                if unary.op == TokenKind::OP_STAR {
                    let operand = unary.get().operand.get().must();
                    let operand_facts = WithoutParentheses(operand).get().facts.get().must();
                    if operand_facts.r#type.get().must().kind == SK::Function {
                        return self.glvalue(operand);
                    }
                    place.storage =
                        crate::compat::cpp_try!(self.operand(operand, ConversionContext::Operand))
                            .value;
                    Self::qualify(&mut place, facts.r#type.get().must());
                    return Ok(place);
                }
            }
            ExprKind::Assign => {
                let assign = e.cast::<BinaryExpr>();
                return if assign.op == TokenKind::OP_ASS {
                    self.assignment(assign)
                } else {
                    self.compound_assignment(assign)
                };
            }
            ExprKind::Binary => {
                let binary = e.cast::<BinaryExpr>();
                if binary.op == TokenKind::OP_DOTSTAR || binary.op == TokenKind::OP_ARROWSTAR {
                    return self.member_pointer_place(binary);
                }
                if binary.op == TokenKind::OP_COMMA {
                    crate::compat::cpp_try!(self.discard(binary.get().left.get().must()));
                    return self.glvalue(binary.get().right.get().must());
                }
            }
            ExprKind::Selection => {
                return self.glvalue(
                    e.cast::<super::super::ast_expressions_h::SelectionExpr>()
                        .get()
                        .selected
                        .node()
                        .must(),
                );
            }
            ExprKind::Subscript => return self.subscript(e.cast()),
            ExprKind::Member => return self.member(e.cast()),
            ExprKind::Conditional => return self.conditional_place(e.cast()),
            ExprKind::Call => {
                let call = e.cast::<CallExpr>();
                if call.get().callee.get().must().facts.is_null() && call.arguments.len() == 1 {
                    return self.reference_cast(e, call.get().arguments.get(0).must().get().must());
                }
                place.storage = crate::compat::cpp_try!(self.call(call, Value::none())).value;
                Self::qualify(&mut place, facts.r#type.get().must());
                return Ok(place);
            }
            ExprKind::TypeTrait => {
                if e.cast::<TypeTraitExpr>().keyword == TokenKind::KW_TYPEID {
                    return self.typeid_place(e.cast());
                }
            }
            ExprKind::Cast => {
                if facts.flags() & kRuntimeCheck != 0 {
                    return self.dynamic_cast_reference(e.cast());
                }
                return self.reference_cast(e, e.cast::<CastExpr>().get().operand.get().must());
            }
            ExprKind::FunctionalCast => {
                let functional = e.cast::<FunctionalCastExpr>();
                if !functional.compound_type.is_null() {
                    return self.compound_literal(functional);
                }
                if let Some(braced) = functional.get().braced.get()
                    && facts.flags() & kReferenceCast != 0
                {
                    return self.reference_cast(e, braced.upcast());
                }
                if functional.arguments.len() == 1 {
                    return self
                        .reference_cast(e, functional.get().arguments.get(0).must().get().must());
                }
                if !functional.braced.is_null() && facts.r#type.get().must().kind == SK::Array {
                    place.storage = crate::compat::cpp_try!(self.array_temporary_cast(
                        functional,
                        false,
                        super::super::lowir_local_kinds_h::SlotKind::Arraytmp,
                    ));
                    return Ok(place);
                }
            }
            ExprKind::BuiltinTrait => {
                let tr = e.cast::<BuiltinTraitExpr>();
                let operand_raw = tr.get().operand.get().must();
                let operand = WithoutParentheses(operand_raw);
                if (tr.r#trait == GnuTrait::RealPart || tr.r#trait == GnuTrait::ImagPart)
                    && operand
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
                    return self.complex_part_place(operand, tr.r#trait == GnuTrait::ImagPart);
                }
                if tr.r#trait == GnuTrait::RealPart {
                    return self.glvalue(operand_raw);
                }
            }
            _ => (),
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            e.location,
            c"a glvalue outside the procedural lowering slice",
        ))
        .into())
    }
    #[inline(never)]
    pub fn reference_cast(
        &self,
        expr: Node<'u, Expr>,
        operand_expr: Node<'u, Expr>,
    ) -> Result<Place, EmissionFailure> {
        let facts = expr.get().facts.get().must();
        let mut place: Place = crate::compat::zeroed::zeroed();
        let binding = WithoutParentheses(operand_expr)
            .get()
            .facts
            .get()
            .must()
            .conversion
            .borrow();
        if facts.flags() & kReferenceCast != 0
            && (operand_expr.kind == ExprKind::BracedInit
                || binding.is_some_and(|binding| {
                    binding.form == ConversionForm::Reference
                        && (!binding.constructor.is_null()
                            || binding.temporary
                            || binding.second == ValueConversion::DerivedToBase)
                }))
        {
            place.storage = crate::compat::cpp_try!(self.bind_reference(
                operand_expr,
                facts.target().must(),
                ConversionContext::Cast,
                false,
            ));
            return Ok(place);
        }
        let operand_facts = WithoutParentheses(operand_expr).get().facts.get().must();
        if operand_facts.category() == ValueCategory::PRValue
            && operand_facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .is_some()
        {
            place.storage = crate::compat::cpp_try!(self.temporary_object(
                operand_expr,
                false,
                super::super::lowir_local_kinds_h::SlotKind::Tmpobj,
            ));
        } else {
            place = crate::compat::cpp_try!(self.glvalue(operand_expr));
        }
        if facts.flags() & (kBaseCast | kDerivedCast) != 0 {
            let from = operand_facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            let to = facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            let upcast = facts.flags() & kBaseCast != 0;
            if upcast
                || crate::compat::cpp_try!(self.lowering_.base_offset(to, from, expr.location)) != 0
            {
                let object = crate::compat::cpp_try!(self.address_of(&place));
                let is_volatile = place.is_volatile;
                place = crate::compat::zeroed::zeroed();
                place.is_volatile = is_volatile;
                place.storage = if upcast {
                    let access = if VirtualBaseCount(from) != 0 {
                        self.member_base_access(operand_expr, false)
                    } else {
                        BaseAccess::Table
                    };
                    crate::compat::cpp_try!(self.to_base(object, from, to, expr.location, access))
                } else {
                    crate::compat::cpp_try!(self.to_derived(object, from, to, expr.location))
                };
            }
        }
        Ok(place)
    }
    pub fn address(&self, expr: Node<'u, Expr>) -> Result<Value, EmissionFailure> {
        let place = crate::compat::cpp_try!(self.glvalue(expr));
        self.address_of(&place)
    }
    pub fn object_pointer(&self, location: u32) -> Result<Value, EmissionFailure> {
        if self.initializer_class_.get().is_some() {
            return Ok(self.initializer_object_.get());
        }
        if !self.closure_this_.get() {
            return self.this_pointer(location);
        }
        let mut captured: Place = crate::compat::zeroed::zeroed();
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        captured.storage =
            crate::compat::cpp_try!(self.field_address(object, self.closure_this_offset_.get()));
        if self.closure_this_copied_.get() {
            return Ok(captured.storage);
        }
        let pointer = self.program_.pointer_type();
        Ok(crate::compat::cpp_try!(self.load(pointer, &captured)).value)
    }
    pub fn object_class_current(&self) -> Option<&'u ClassEntity> {
        if let Some(cls) = self.initializer_class_.get() {
            Some(cls)
        } else if self.closure_this_.get() {
            self.closure_this_class_.get()
        } else {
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
                .must()
                .unqualified_type()
                .class_entity()
        }
    }
    pub(super) fn function_place(
        &self,
        function: &'u FunctionEntity,
        ty: Option<&'u SemanticType>,
        location: u32,
    ) -> Result<Place, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        if let Some(ty) = ty {
            Self::qualify(&mut place, ty);
        }
        if function.member.get() && !function.is_static.get() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"member functions are outside the procedural lowering slice",
            ))
            .into());
        }
        crate::compat::cpp_try!(self.lowering_.demand(
            function,
            super::super::program_lowering_h::EntryVariant::Complete
        ));
        place.storage = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.function_symbol(function)
        ));
        Ok(place)
    }
    pub fn function_address(
        &self,
        function: &'u FunctionEntity,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let place = crate::compat::cpp_try!(self.function_place(
            function,
            function.base.r#type.get(),
            location,
        ));
        self.address_of(&place)
    }
    pub fn member_base_access(&self, base: Node<'u, Expr>, arrow: bool) -> BaseAccess {
        let e = WithoutParentheses(base);
        let Some(facts) = e.get().facts.get() else {
            return BaseAccess::Table;
        };
        let Some(ty) = facts.r#type.get() else {
            return BaseAccess::Table;
        };
        if arrow {
            return if ty.unqualified_type().kind == SK::Pointer && !NonNullPointer(e) {
                BaseAccess::Nullable
            } else {
                BaseAccess::Table
            };
        }
        if ty.unqualified_type().kind != SK::Class {
            return BaseAccess::Table;
        }
        if e.kind != ExprKind::Id {
            return if facts.category() == ValueCategory::PRValue {
                BaseAccess::Complete
            } else {
                BaseAccess::Table
            };
        }
        if facts.flags() & kImplicitThis == 0
            && let Some(entity) = facts.entity.get()
            && (entity.kind() == EntityKind::Variable || entity.kind() == EntityKind::Parameter)
            && entity
                .r#type
                .get()
                .is_some_and(|ty| ty.unqualified_type().kind == SK::Class)
        {
            BaseAccess::Complete
        } else {
            BaseAccess::Table
        }
    }
    #[inline(never)]
    pub fn member_place(
        &self,
        mut object: Value,
        mut from: Option<&'u ClassEntity>,
        member: GraphRef<'u, VariableEntity>,
        ty: &'u SemanticType,
        location: u32,
        access: BaseAccess,
    ) -> Result<Place, EmissionFailure> {
        let member_ref = member.get();
        if member_ref.bit_field.get() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a bit-field glvalue outside the supported forms",
            ))
            .into());
        }
        let mut anonymous = 0;
        let holder = crate::compat::cpp_try!(self.lowering_.member_holder(
            member_ref,
            from,
            &mut anonymous,
            location,
        ));
        object =
            crate::compat::cpp_try!(self.anonymous_object(object, &mut from, holder, location));
        if let (Some(from_cls), Some(holder_cls)) = (from, holder) {
            object = crate::compat::cpp_try!(
                self.to_base(object, from_cls, holder_cls, location, access,)
            );
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        let member_offset =
            crate::compat::cpp_try!(self.lowering_.member_offset(member_ref, location));
        place.storage = crate::compat::cpp_try!(
            self.field_address(object, anonymous.wrapping_add(member_offset))
        );
        if Self::union_member(Some(member))
            || holder.is_some_and(|holder| holder.key.get() == TokenKind::KW_UNION)
            || from.is_some_and(|from| from.key.get() == TokenKind::KW_UNION)
        {
            crate::compat::cpp_try!(self.mark_untyped(place.storage));
        }
        if member_ref.base.r#type.get().must().is_reference() {
            place.storage =
                crate::compat::cpp_try!(self.load(self.program_.pointer_type(), &place)).value;
        }
        Self::qualify(&mut place, ty);
        Ok(place)
    }
    #[inline(never)]
    pub fn load_glvalue(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let facts = WithoutParentheses(expr).get().facts.get().must();
        let ty = facts.r#type.get().must();
        let place = crate::compat::cpp_try!(self.glvalue(expr));
        if place.has_known && (!place.is_volatile || place.is_atomic) {
            return Ok(place.known);
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if ty.kind == SK::Class
            && self.lowering_.analyzer().c_source()
            && crate::compat::cpp_try!(self.lowering_.size_of(ty, expr.location)) == 0
        {
            return self.zero_object_value(storage);
        }
        if place.is_atomic
            && Self::uses_atomic_buffer(storage)
            && self.lowering_.analyzer().c_source()
        {
            return self.read_c_atomic_value(ty, storage, &place, expr.location);
        }
        if place.is_volatile && storage.is_object() && self.lowering_.analyzer().c_source() {
            let mut snapshot: Place = crate::compat::zeroed::zeroed();
            snapshot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Tmpobj, storage)
            ));
            let source = crate::compat::cpp_try!(self.address_of(&place));
            let destination = crate::compat::cpp_try!(self.address_of(&snapshot));
            crate::compat::cpp_try!(self.copy_volatile_record(
                ty,
                source,
                destination,
                true,
                false,
                expr.location,
            ));
            return self.load(storage, &snapshot);
        }
        self.load(storage, &place)
    }
    pub fn non_odr_place(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        ty: &'u SemanticType,
        location: u32,
    ) -> Result<Place, EmissionFailure> {
        use super::super::analyzer_h::Analyzer;
        let variable_ref = variable.get();
        if Analyzer::OriginalStorageAvailable(variable_ref) {
            return self.variable_place(Some(variable.upcast()), Some(ty), location);
        }
        let Some(value) = crate::compat::cpp_try!(
            self.lowering_
                .evaluated_value(variable_ref)
                .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
        ) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a non-odr-use without a published constant value",
            ))
            .into());
        };
        let mut place: Place = crate::compat::zeroed::zeroed();
        Self::qualify(&mut place, ty);
        if variable_ref.base.r#type.get().must().is_reference() {
            if !crate::compat::cpp_try!(self.constant_address(
                &value.to_draft(),
                &mut place.storage,
                location,
            )) {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a usable reference without a constant referent address",
                ))
                .into());
            }
        } else {
            let symbol =
                crate::compat::cpp_try!(self.lowering_.constant_temporary(Some(value), location));
            if symbol == kNoId {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a non-odr-use without a constant storage image",
                ))
                .into());
            }
            place.storage = Value::symbol(symbol);
        }
        Ok(place)
    }
    #[inline(never)]
    pub fn variable_place(
        &self,
        entity: Option<GraphRef<'u, Entity>>,
        ty: Option<&'u SemanticType>,
        location: u32,
    ) -> Result<Place, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        if let Some(ty) = ty {
            Self::qualify(&mut place, ty);
        }
        let Some(entity) = entity else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a name without an entity"
            ))
            .into());
        };
        if entity.kind() == EntityKind::Function {
            return self.function_place(entity.cast::<FunctionEntity>().get(), ty, location);
        }
        if let Some(member) = entity.downcast::<VariableEntity>()
            && member.member.get()
        {
            let member_ref = member.get();
            let mut offset = 0;
            let home = crate::compat::cpp_try!(self.lowering_.member_home(
                member_ref,
                &mut offset,
                location,
            ))
            .must();
            if home.anonymous.get()
                && let Some(storage) = home.storage.get()
            {
                let object = storage.entity.handle().must().cast::<VariableEntity>();
                let outer = crate::compat::cpp_try!(self.variable_place(
                    Some(object.upcast()),
                    object.get().base.r#type.get(),
                    location,
                ));
                let member_offset =
                    crate::compat::cpp_try!(self.lowering_.member_offset(member_ref, location));
                let address = crate::compat::cpp_try!(self.address_of(&outer));
                place.storage = crate::compat::cpp_try!(
                    self.field_address(address, offset.wrapping_add(member_offset))
                );
                if Self::union_member(Some(member)) {
                    crate::compat::cpp_try!(self.mark_untyped(place.storage));
                }
                return Ok(place);
            }
        }
        self.object_variable_place(entity, ty, location, place)
    }

    fn object_variable_place(
        &self,
        entity: GraphRef<'u, Entity>,
        ty: Option<&'u SemanticType>,
        location: u32,
        mut place: Place,
    ) -> Result<Place, EmissionFailure> {
        let index = self.local_index_.find(entity.as_ptr().cast());
        let reference;
        if index != PointerMap::kMissing && self.locals_.at(index as usize).captured {
            let displacement = self.locals_.at(index as usize).slot as u64;
            let object = crate::compat::cpp_try!(self.this_pointer(location));
            place.storage = crate::compat::cpp_try!(self.field_address(object, displacement));
            reference = self.locals_.at(index as usize).reference;
        } else if index != PointerMap::kMissing {
            let local = self.locals_.at(index as usize);
            place.storage = if local.address.kind != ValueKind::None {
                local.address
            } else {
                Value::slot(local.slot)
            };
            reference = local.reference;
        } else {
            if let Some(alias) = super::super::binding_records_h::BindingAlias(Some(entity)) {
                let decomposition = alias.get().decomposition.get().must();
                let base = crate::compat::cpp_try!(self.variable_place(
                    decomposition.object.handle().map(GraphRef::upcast),
                    decomposition.r#type.get(),
                    location,
                ));
                let object = crate::compat::cpp_try!(self.address_of(&base));
                if decomposition.form()
                    == super::super::binding_records_h::DecompositionForm::Members
                {
                    return self.member_place(
                        object,
                        decomposition
                            .r#type
                            .get()
                            .must()
                            .unqualified_type()
                            .class_entity(),
                        alias.get().member.handle().must(),
                        ty.must(),
                        location,
                        BaseAccess::Table,
                    );
                }
                let i64 = Type::scalar(TypeKind::I64);
                let element = alias.get().base.base.r#type.get().must();
                if element.unqualified_type().kind == SK::Class || element.kind == SK::Array {
                    let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
                    let displacement = crate::compat::cpp_try!(
                        self.integer(i64, (alias.index.get() as u64).wrapping_mul(size))
                    );
                    place.storage = crate::compat::cpp_try!(self.index(
                        Type::scalar(TypeKind::I8),
                        super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                        object,
                        &displacement,
                    ))
                    .value;
                } else {
                    let displacement =
                        crate::compat::cpp_try!(self.integer(i64, alias.index.get() as u64));
                    let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
                    place.storage = crate::compat::cpp_try!(self.index(
                        storage,
                        super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                        object,
                        &displacement,
                    ))
                    .value;
                }
                return Ok(place);
            }
            if let Some(variable) = entity.downcast::<VariableEntity>()
                && (variable.is_static.get()
                    || (variable.is_thread_local().get() && !variable.is_extern.get()))
                && entity.get().owner.get().is_some_and(|owner| {
                    owner.kind == ScopeKind::Block || owner.kind == ScopeKind::Function
                })
            {
                let global = self.lowering_.local_static_symbol(variable.get());
                if global == kNoId {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a static local variable of a function not lowered first",
                    ))
                    .into());
                }
                place.storage = Value::symbol(global);
                reference = entity.get().r#type.get().must().is_reference();
            } else {
                let Some(variable) = entity.downcast::<VariableEntity>() else {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a name outside the procedural lowering slice",
                    ))
                    .into());
                };
                let variable_ref = variable.get();
                if variable_ref.c_stack_pointer().get() {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a stack-pointer register variable has no writable storage",
                    ))
                    .into());
                }
                let block_extern = variable_ref.is_extern.get()
                    && variable_ref
                        .base
                        .owner
                        .get()
                        .is_some_and(|owner| owner.kind == ScopeKind::Block);
                let static_member = !variable_ref.member.get()
                    && variable_ref
                        .base
                        .owner
                        .get()
                        .is_some_and(|owner| owner.kind == ScopeKind::Class);
                if variable_ref.is_predefined_name() {
                    place.storage = Value::symbol(crate::compat::cpp_try!(
                        self.lowering_.predefined_variable(variable)
                    ));
                    return Ok(place);
                }
                if variable_ref.member.get()
                    || variable_ref.base.owner.get().is_none_or(|owner| {
                        owner.kind != ScopeKind::Namespace && !block_extern && !static_member
                    })
                {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a variable outside the procedural lowering slice",
                    ))
                    .into());
                }
                let mut referent = Value::none();
                let evaluated = if variable_ref.is_constexpr.get()
                    && variable_ref.base.r#type.get().must().is_reference()
                    && !crate::compat::cpp_try!(
                        self.lowering_.read_through_storage(Some(variable_ref))
                    ) {
                    crate::compat::cpp_try!(
                        self.lowering_
                            .evaluated_value(variable_ref)
                            .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
                    )
                } else {
                    None
                };
                if let Some(evaluated) = evaluated
                    && crate::compat::cpp_try!(self.constant_address(
                        &evaluated.to_draft(),
                        &mut referent,
                        location,
                    ))
                {
                    place.storage = referent;
                    return Ok(place);
                }
                place.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.variable_symbol(variable_ref)
                ));
                reference = variable_ref.base.r#type.get().must().is_reference();
                if variable_ref.is_thread_local().get() && self.lowering_.analyzer().c_source() {
                    place.storage = crate::compat::cpp_try!(self.address_of(&place));
                } else if variable_ref.is_thread_local().get() {
                    let mut wrapper = self.lowering_.thread_local_wrapper(variable_ref);
                    if wrapper == PointerMap::kMissing
                        && variable_ref.defined.get()
                        && self.program_.symbol(place.storage.index as usize).kind
                            == super::super::lowir_program_h::SymbolKind::Unresolved
                    {
                        wrapper =
                            crate::compat::cpp_try!(self.lowering_.thread_local_wrapper_symbol(
                                place.storage.index,
                                variable_ref,
                                true,
                            ));
                    } else if wrapper == PointerMap::kMissing
                        && !variable_ref.defined.get()
                        && !crate::compat::cpp_try!(
                            self.lowering_.unit_local_variable(variable_ref)
                        )
                    {
                        wrapper = crate::compat::cpp_try!(
                            self.lowering_
                                .external_thread_local_wrapper(place.storage.index, variable_ref)
                        );
                    }
                    if wrapper != PointerMap::kMissing {
                        place.storage = crate::compat::cpp_try!(self.emit_call(
                            self.program_.pointer_type(),
                            Value::symbol(wrapper),
                            self.arguments_.len(),
                            kNoId,
                            false,
                            false,
                        ));
                    } else {
                        place.storage = crate::compat::cpp_try!(self.address_of(&place));
                    }
                }
            }
        }
        if reference {
            let mut holder: Place = crate::compat::zeroed::zeroed();
            holder.storage = place.storage;
            place.storage =
                crate::compat::cpp_try!(self.load(self.program_.pointer_type(), &holder)).value;
        }
        Ok(place)
    }

    pub fn immediate_rvalue(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().facts.get().must();
        let ty = facts.r#type.get().must();
        if super::super::conversions_h::IsVoid(ty) {
            return Ok(crate::compat::zeroed::zeroed());
        }
        if facts.category() != ValueCategory::PRValue {
            let place = crate::compat::cpp_try!(self.glvalue(expr));
            if ty.kind == SK::Array || ty.kind == SK::Function {
                return Ok(RValue {
                    value: crate::compat::cpp_try!(self.address_of(&place)),
                    r#type: self.program_.pointer_type(),
                });
            }
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            return self.load(storage, &place);
        }
        let value = crate::compat::cpp_try!(self.immediate_result(expr)).must();
        let value_draft = value.to_draft();
        let mut out: RValue = crate::compat::zeroed::zeroed();
        if crate::compat::cpp_try!(self.constant_rvalue(&value_draft, ty, &mut out, expr.location))
        {
            return Ok(out);
        }
        if value_draft.kind == ConstKind::MemberPointer {
            return self.member_pointer_constant(&value_draft, expr.location);
        }
        if ty.unqualified_type().class_entity().is_some() {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage =
                crate::compat::cpp_try!(self.temporary_object(expr, false, SlotKind::Tmpobj));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            return self.load(storage, &place);
        }
        Err(crate::compat::cpp_try!(LoweringError::new(
            expr.location,
            c"an immediate result without a constant representation",
        ))
        .into())
    }
    #[inline(never)]
    pub(in super::super) fn immediate_result(
        &self,
        expr: Node<'u, Expr>,
    ) -> Result<Option<&'u super::super::constant_values_h::ConstValue>, EmissionFailure> {
        if self.source_site_.get() == Self::kNoSourceSite
            && let Some(immediate) = expr.get().facts.get().must().immediate()
        {
            return Ok(Some(immediate));
        }
        let value = crate::compat::cpp_try!(
            self.lowering_
                .analyzer()
                .immediate_result(expr, self.source_site_.get(), self.function(), None)
                .map_err(SymbolFailure::from)
        );
        let Some(value) = value else {
            let location = if self.source_site_.get() != Self::kNoSourceSite {
                self.source_site_.get()
            } else {
                expr.location
            };
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an immediate invocation is not a constant expression at this use",
            ))
            .into());
        };
        Ok(Some(value))
    }
    #[inline(never)]
    pub fn constant_rvalue(
        &self,
        value: &super::super::constant_values_h::ConstValueDraft<'u>,
        ty: &'u SemanticType,
        out: &mut RValue,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        match value.kind {
            ConstKind::Integer => {
                if !storage.is_integer() {
                    return Ok(false);
                }
                *out = if super::super::integral_arithmetic_h::IsWideIntegral(ty) {
                    crate::compat::cpp_try!(self.integer_bits(
                        storage,
                        &super::super::lowir_instruction_h::Literal {
                            low: value.bits(),
                            high: value.high_bits(),
                        },
                    ))
                } else {
                    crate::compat::cpp_try!(self.integer_semantic(ty, value.bits()))
                };
                Ok(true)
            }
            ConstKind::Floating => {
                if super::super::program_lowering_h::SoftFloatOf(ty)
                    == super::super::program_lowering_h::SoftFloat::BFloat
                {
                    let mut floating: super::super::program_lowering_h::StaticValue<'u> =
                        crate::compat::zeroed::zeroed();
                    let mut encoded: super::super::program_lowering_h::StaticValue<'u> =
                        crate::compat::zeroed::zeroed();
                    floating.kind = super::super::program_lowering_h::StaticValueKind::Floating;
                    floating.floating = value.floating();
                    if !crate::compat::cpp_try!(
                        super::super::soft_float_lowering_cpp::SoftStaticValue(
                            &floating,
                            None,
                            super::super::program_lowering_h::SoftFloat::BFloat,
                            &mut encoded,
                        )
                    ) {
                        return Ok(false);
                    }
                    *out = crate::compat::cpp_try!(self.soft_constant(
                        super::super::program_lowering_h::SoftFloat::BFloat,
                        encoded.bits,
                        0,
                    ));
                    return Ok(true);
                }
                if !storage.is_float() {
                    return Ok(false);
                }
                let bits =
                    crate::compat::cpp_try!(super::super::lowir_literals_cpp::float_literal(
                        storage.kind(),
                        value.floating().value,
                    ));
                *out = crate::compat::cpp_try!(self.floating(storage, &bits));
                Ok(true)
            }
            ConstKind::Binary128 => {
                *out = crate::compat::cpp_try!(self.soft_constant(
                    SoftFloat::Quad,
                    value.bits(),
                    value.high_bits(),
                ));
                Ok(true)
            }
            ConstKind::Pointer => {
                if !storage.is_pointer() {
                    return Ok(false);
                }
                out.r#type = storage;
                if value.root == RootKind::Null {
                    *out = crate::compat::cpp_try!(self.integer(storage, 0));
                    return Ok(true);
                }
                if !crate::compat::cpp_try!(self.constant_address(value, &mut out.value, location))
                {
                    return Ok(false);
                }
                if value.address_offset() == 0 {
                    let mut designated: Place = crate::compat::zeroed::zeroed();
                    designated.storage = out.value;
                    out.value = crate::compat::cpp_try!(self.address_of(&designated));
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
    #[inline(never)]
    pub fn constant_address(
        &self,
        value: &super::super::constant_values_h::ConstValueDraft<'u>,
        out: &mut Value,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        if value.kind != ConstKind::Pointer {
            return Ok(false);
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        match value.root {
            RootKind::Variable => {
                let variable = value
                    .address_entity()
                    .as_entity()
                    .must()
                    .cast::<VariableEntity>();
                let variable_ref = variable.get();
                let owner = variable_ref.base.owner.get();
                if variable_ref.is_static.get()
                    && owner.is_some_and(|owner| {
                        owner.kind == ScopeKind::Block || owner.kind == ScopeKind::Function
                    })
                {
                    place = crate::compat::cpp_try!(self.variable_place(
                        Some(variable.upcast()),
                        variable_ref.base.r#type.get(),
                        location,
                    ));
                } else {
                    if owner.is_none_or(|owner| {
                        owner.kind != ScopeKind::Namespace && owner.kind != ScopeKind::Class
                    }) || variable_ref.is_thread_local().get()
                    {
                        return Ok(false);
                    }
                    place.storage = Value::symbol(crate::compat::cpp_try!(
                        self.lowering_.variable_symbol(variable_ref)
                    ));
                }
            }
            RootKind::Literal => {
                place.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_
                        .string_literal(value.address_entity().as_expr().must().cast(), None)
                ));
            }
            RootKind::Temporary => {
                let temporary = crate::compat::cpp_try!(
                    self.lowering_
                        .constant_temporary(value.address_entity().as_temp(), location)
                );
                if temporary == kNoId {
                    return Ok(false);
                }
                place.storage = Value::symbol(temporary);
            }
            RootKind::Function => {
                let function = value
                    .address_entity()
                    .as_entity()
                    .must()
                    .cast::<FunctionEntity>()
                    .get();
                crate::compat::cpp_try!(self.lowering_.demand(
                    function,
                    super::super::program_lowering_h::EntryVariant::Complete
                ));
                place.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.function_symbol(function)
                ));
            }
            RootKind::TypeInfo => {
                place.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_
                        .type_information(value.address_entity().as_type().must())
                ));
            }
            _ => return Ok(false),
        }
        *out = place.storage;
        if value.address_offset() != 0 {
            let offset = crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::I64), value.address_offset() as u64)
            );
            let address = crate::compat::cpp_try!(self.address_of(&place));
            *out = crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                super::super::ir_symbol_model_h::IPK_NONE.0,
                address,
                &offset,
            ))
            .value;
        }
        Ok(true)
    }
}
