use super::*;

struct ReferenceCast<'a> {
    target: &'a Type,
    cast: TokenKind,
    c_style: bool,
    reinterpret: bool,
    constness: bool,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn binding_expression(
        &self,
        expr: Node<'a, Expr>,
        name: Option<RefNode<'a, Name>>,
        result: LookupResult<'a>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::binding_records_h::BindingAlias;
        use super::super::semantic_types_h::Constant;
        let binding_node = result.binding.must();
        let binding = binding_node.as_ref();
        if !self.c_inline_constraint_.is_null() {
            self.note_c_inline_reference(binding, expr.location);
        }
        let scope_ref = scope.map(ArenaNode::as_ref);
        match binding.kind {
            BindingKind::PendingType => Err(Self::error(
                self,
                expr.location,
                Message::new(c"an inferred C object is used in its own initializer"),
            )),
            BindingKind::Variable => self.variable_binding_expression(
                expr,
                name,
                scope,
                binding_node,
                binding,
                scope_ref,
            ),
            BindingKind::Parameter => {
                let Some(binding_ty) = binding.r#type.get() else {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.location,
                        Message::new(c"a parameter whose type's substitution failed"),
                        false,
                    ));
                    return Ok(None);
                };
                let mut ty = crate::compat::cpp_try!(ParameterObjectType(self.types_, binding_ty));
                if let Some(referee) = ty.referee() {
                    ty = referee;
                }
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    Some(ty),
                    ValueCategory::LValue,
                ));
                facts.set_link_graph(|f| &f.entity, binding.entity.handle());
                crate::compat::cpp_try!(self.local_name(
                    Some(expr),
                    Some(facts.as_ref()),
                    binding.entity.handle(),
                    scope,
                ));
                Ok(Some(facts.as_ref()))
            }
            BindingKind::Function => self.function_binding_expression(
                expr,
                name,
                result,
                binding_node,
                binding,
                scope_ref,
            ),
            BindingKind::Enumerator => {
                if name.is_none_or(|n| !n.qualified()) {
                    crate::compat::cpp_try!(Self::check_unqualified_access(
                        self,
                        binding,
                        scope_ref,
                        expr.location,
                    ));
                }
                let enumerator = binding.entity.handle().must().cast::<EnumeratorEntity>();
                let enum_ref = enumerator.get();
                if !enum_ref.argument.is_null() {
                    return self
                        .argument_name(expr, enum_ref)
                        .map(|facts| Some(facts.as_ref()));
                }
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    enum_ref.value.get().r#type,
                    ValueCategory::PRValue,
                ));
                facts.set_link_graph(|f| &f.entity, Some(enumerator.upcast()));
                facts.as_ref().or_flags(kFolded);
                if enum_ref.is_wide()
                    && super::super::integral_arithmetic_h::IsWideIntegral(
                        facts.as_ref().r#type.get().must(),
                    )
                {
                    facts
                        .as_ref()
                        .or_flags(super::super::expression_facts_h::kWideFolded);
                }
                facts.as_ref().set_value(enum_ref.value.get().bits);
                Ok(Some(facts.as_ref()))
            }
            BindingKind::Type | BindingKind::TypeAlias => {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"type name used as a value"),
                    false,
                ));
                Ok(None)
            }
            _ => Err(Self::error(
                self,
                expr.location,
                Message::new(c"namespace name used as a value"),
            )),
        }
    }

    fn function_binding_expression(
        &self,
        expr: Node<'a, Expr>,
        name: Option<RefNode<'a, Name>>,
        result: LookupResult<'a>,
        binding_node: ArenaNode<'a, Binding>,
        binding: &'a Binding,
        scope_ref: Option<&'a Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::binding_records_h::BindingAlias;
        use super::super::semantic_types_h::Constant;

        let function_handle = binding.entity.handle().must().cast::<FunctionEntity>();
        let function = function_handle.get();
        if self.c_pedantic_.get() && self.unevaluated_.get() == 0 && function.internal_linkage.get()
        {
            let target = function.denotes.get().unwrap_or(function);
            if !target.defined.get() && !target.c_definition_required().get() {
                target.c_definition_required().set(true);
                self.c_function_constraints_.push(
                    super::super::analyzer_h::CFunctionConstraint {
                        function: target,
                        location: expr.location,
                        definition_required: true,
                        message: Some(
                            c"a C function with internal linkage is used but never defined",
                        ),
                    },
                )?;
            }
        }
        let several = result
            .functions
            .is_some_and(|functions| !functions.next.is_null())
            || function.templated.get();
        self.naming_class_.set(None);
        if let Some(owner) = function.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            let home = owner.entity.get_as::<ClassEntity>().must();
            self.naming_class_.set(
                if name.is_some_and(|n| n.qualified())
                    && let Some(ps) = self.last_prefix_.get().scope
                    && ps.kind == ScopeKind::Class
                {
                    ps.get().entity.get_as::<ClassEntity>()
                } else {
                    Some(crate::compat::cpp_try!(self.naming_class(home, scope_ref)))
                },
            );
        }
        let mut member = false;
        let mut node = result.functions.map(ArenaNode::as_ref);
        while let Some(current) = node {
            if member {
                break;
            }
            let candidate = current
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            member = candidate.member.get() && !candidate.is_static.get();
            node = current.next.get();
        }
        if result.functions.is_none() {
            member = function.member.get() && !function.is_static.get();
        }
        if member && let Some(this_type) = self.body_this_type() {
            let current = ClassOfRef(this_type.element_type().must());
            let owner = function
                .base
                .owner
                .get()
                .and_then(|o| o.entity.get_as::<ClassEntity>());
            member = match (owner, current) {
                (Some(owner), Some(current)) => {
                    ptr::eq(owner, current)
                        || crate::compat::cpp_try!(
                            self.conversions().is_base_of(Some(owner), Some(current))
                        )
                }
                _ => false,
            };
        } else {
            member = false;
        }
        if member {
            let this_object_ty = self.body_this_type().must().element_type().must();
            let object = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<ExprFacts>());
            object.set_link_ref(|f| &f.r#type, Some(this_object_ty));
            object.as_ref().set_category(ValueCategory::LValue);
            let current = ClassOfRef(this_object_ty);
            let naming = self.naming_class_.get().or(current);
            if !function.is_static.get()
                && let Some(current) = current
                && !crate::compat::cpp_try!(self.member_subobject(
                    expr,
                    function_handle.upcast(),
                    current,
                    naming,
                    expr.location,
                ))
            {
                return Ok(None);
            }
            return self.member_of_object(
                expr,
                ObjectView {
                    ty: this_object_ty,
                    category: ValueCategory::LValue,
                    potential_result: false,
                },
                binding_node,
                result.functions,
                true,
            );
        }
        if !several
            && !self.callee_name_.get()
            && !crate::compat::cpp_try!(self.require_deduced(function, expr.location))
        {
            return Ok(None);
        }
        if !several
            && !self.callee_name_.get()
            && function.builtin.get() == BuiltinFunction::Intrinsic
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"a builtin expanded where it is called named other than in a call"),
                false,
            ));
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr,
            if several {
                None
            } else {
                Some(function.base.r#type.get().must().canonical_type())
            },
            ValueCategory::LValue,
        ));
        let func_node = binding_node
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        facts.set_link(|f| &f.entity, Some(func_node.upcast()));
        facts.set_tagged_p0(|f| &f.data, result.functions.map(ArenaNode::as_ref));
        self.last_functions_.set(result.functions);
        self.last_callee_function_.set(Some(func_node));
        if !self.callee_name_.get()
            && !several
            && function.member.get()
            && !function.is_static.get()
        {
            facts.as_ref().or_flags(kBoundMember);
        }
        if several {
            facts.as_ref().or_flags(kOverloadSet);
        } else if !self.callee_name_.get() {
            crate::compat::cpp_try!(self.check_not_deleted(function, expr.location));
            crate::compat::cpp_try!(self.odr_use_node(func_node, false, Some(expr)));
            self.last_functions_.set(result.functions);
            self.last_callee_function_.set(Some(func_node));
        }
        Ok(Some(facts.as_ref()))
    }

    fn variable_binding_expression(
        &self,
        expr: Node<'a, Expr>,
        name: Option<RefNode<'a, Name>>,
        scope: Option<ArenaNode<'a, Scope>>,
        binding_node: ArenaNode<'a, Binding>,
        binding: &'a Binding,
        scope_ref: Option<&'a Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::binding_records_h::BindingAlias;
        use super::super::semantic_types_h::Constant;

        let variable = binding.entity.handle().must().cast::<VariableEntity>();
        let var_ref = variable.get();
        let owner = var_ref.base.owner.get();
        if let Some(owner) = owner
            && owner.kind == ScopeKind::Class
            && let Some(mut home) = owner.entity.get_as::<ClassEntity>()
        {
            while home.anonymous.get()
                && let Some(storage) = home.storage.get()
                && let Some(storage_owner) =
                    storage.entity.get().and_then(|entity| entity.owner.get())
                && storage_owner.kind == ScopeKind::Class
            {
                home = storage_owner.entity.get_as::<ClassEntity>().must();
            }
            if home.anonymous.get() && !home.storage.is_null() {
                let var_ty = var_ref.base.r#type.get().must();
                let ty = var_ty.referee().unwrap_or(var_ty);
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    Some(ty),
                    ValueCategory::LValue,
                ));
                facts.as_ref().or_flags(
                    kAnonymousMember
                        | if var_ref.bit_field.get() {
                            kBitField
                        } else {
                            0
                        },
                );
                facts.set_link_graph(|f| &f.entity, Some(variable.upcast()));
                return Ok(Some(facts.as_ref()));
            }
            if self.last_prefix_.get().scope.is_none() || name.is_none_or(|n| !n.qualified()) {
                let declaring = binding
                    .declared_in
                    .get()
                    .filter(|s| s.kind == ScopeKind::Class)
                    .and_then(|s| s.entity.get_as::<ClassEntity>());
                let naming = crate::compat::cpp_try!(self.naming_class(
                    declaring.filter(|d| d.anonymous.get()).unwrap_or(home),
                    scope_ref,
                ));
                crate::compat::cpp_try!(Self::check_access(
                    self,
                    Some(binding),
                    Some(naming),
                    if var_ref.member.get() {
                        Some(naming)
                    } else {
                        None
                    },
                    scope_ref,
                    expr.location,
                ));
            }
            if var_ref.member.get() {
                if !crate::compat::cpp_try!(self.implicit_object(home)) {
                    crate::compat::cpp_try!(self.evaluated_error(
                        expr.location,
                        c"non-static data member used without an object",
                    ));
                    let var_ty = var_ref.base.r#type.get().must();
                    let ty = var_ty.referee().unwrap_or(var_ty);
                    let facts = crate::compat::cpp_try!(self.new_facts_node(
                        expr,
                        Some(ty),
                        ValueCategory::LValue,
                    ));
                    facts.set_link_graph(|f| &f.entity, Some(variable.upcast()));
                    return Ok(Some(facts.as_ref()));
                }
                if self.body_field(|body| &body.lambda).flatten().is_some() {
                    crate::compat::cpp_try!(self.capture_this(expr.location));
                }
                let this_object_ty = self.body_this_type().must().element_type().must();
                let object = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<ExprFacts>());
                object.set_link_ref(|f| &f.r#type, Some(this_object_ty));
                object.as_ref().set_category(ValueCategory::LValue);
                let current = ClassOfRef(this_object_ty);
                let naming = if name.is_some_and(|n| n.qualified())
                    && let Some(ps) = self.last_prefix_.get().scope
                    && ps.kind == ScopeKind::Class
                {
                    ps.get().entity.get_as::<ClassEntity>()
                } else {
                    current
                };
                if let (Some(current), Some(naming)) = (current, naming)
                    && !crate::compat::cpp_try!(self.member_subobject(
                        expr,
                        variable.upcast(),
                        current,
                        Some(naming),
                        expr.location,
                    ))
                {
                    return Ok(None);
                }
                return self.member_of_object(
                    expr,
                    ObjectView {
                        ty: this_object_ty,
                        category: ValueCategory::LValue,
                        potential_result: false,
                    },
                    binding_node,
                    None,
                    true,
                );
            }
        }
        if let Some(templ) = var_ref.templ.get()
            && !templ.argument_pointer().is_null()
            && let Some(var_ty) = var_ref.base.r#type.get()
            && var_ty.kind == TypeKind::Array
            && !var_ty.has_array_bound()
            && var_ty.owner.is_null()
            && self.template_depth_.get() == 0
            && self.semantic()
        {
            crate::compat::cpp_try!(self.instantiate_variable(var_ref));
        }
        let mut ty = if self.c_source_.get() {
            binding.r#type.get().must()
        } else {
            var_ref.base.r#type.get().must()
        };
        if let Some(referee) = ty.referee() {
            ty = referee;
        }
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr, Some(ty), ValueCategory::LValue,));
        facts.set_link_graph(|f| &f.entity, Some(variable.upcast()));
        let alias = BindingAlias(facts.as_ref().entity.handle());
        if alias.is_some_and(|alias| {
            alias
                .member
                .get()
                .is_some_and(|member| member.bit_field.get())
        }) {
            facts.as_ref().or_flags(kBitField);
        }
        if owner.is_some_and(|o| o.kind == ScopeKind::Class) {
            crate::compat::cpp_try!(self.static_constant(facts, variable));
        } else if let Some(templ) = var_ref.templ.get()
            && !templ.argument_pointer().is_null()
            && self.semantic()
            && self.template_depth_.get() == 0
        {
            let mut value = Constant::zero();
            if IsIntegralOrUnscopedEnum(ty)
                && crate::compat::cpp_try!(self.variable_constant(var_ref, &mut value))
            {
                facts.as_ref().or_flags(kStaticConstant);
                facts.as_ref().set_value(value.bits);
            }
        } else if owner.is_some_and(|o| o.kind == ScopeKind::Block || o.kind == ScopeKind::Function)
        {
            crate::compat::cpp_try!(self.local_name(
                Some(expr),
                Some(facts.as_ref()),
                Some(variable.upcast()),
                scope,
            ));
        }
        Ok(Some(facts.as_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn explicit_conversion(
        &self,
        expr: Node<'a, Expr>,
        target: Option<&'a Type>,
        operand: Option<Node<'a, Expr>>,
        cast: TokenKind,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::expression_facts_h::{kBaseCast, kDerivedCast};
        let scope_node = scope.must();
        let Some(source) = crate::compat::cpp_try!(self.typed(operand, scope_node)) else {
            return Ok(None);
        };
        let operand = operand.must();
        let target = target.must();
        let c_style = cast == TokenKind::OP_LPAREN;
        let reinterpret = c_style || cast == TokenKind::KW_REINTERPET_CAST;
        let constness = c_style || cast == TokenKind::KW_CONST_CAST;
        if source.flags() & kOverloadSet != 0 {
            let Some(function) = crate::compat::cpp_try!(self.select_overloaded(
                source,
                target,
                expr.location,
                cast != TokenKind::KW_CONST_CAST && cast != TokenKind::KW_REINTERPET_CAST,
            )) else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr.location,
                    Message::new(c"no overloaded function matches the cast's type"),
                    false,
                ));
                return Ok(None);
            };
            crate::compat::cpp_try!(self.resolve_overloaded(operand, function));
            if self.failed() {
                return Ok(None);
            }
        }
        if !crate::compat::cpp_try!(self.check_resolved(operand)) {
            return Ok(None);
        }
        let unqualified = target.unqualified_type();
        if unqualified.extended_vector()
            && IsArithmetic(source.r#type.get().must())
            && (cast == TokenKind::KW_STATIC_CAST || cast == TokenKind::OP_LPAREN)
        {
            if self
                .convert_node(operand, unqualified.element_type().must(), true, false)?
                .is_none()
            {
                return Ok(None);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr,
                Some(unqualified),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if target.is_reference() {
            return self.explicit_reference_conversion(
                expr,
                operand,
                source,
                scope,
                ReferenceCast {
                    target,
                    cast,
                    c_style,
                    reinterpret,
                    constness,
                },
            );
        }
        if IsVoid(target) {
            crate::compat::cpp_try!(self.potential_use(operand, None, true));
            crate::compat::cpp_try!(self.check_temporary_destruction(Some(source), expr.location));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr,
                Some(target.unqualified_type()),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        let goal = target.unqualified_type();
        if goal.kind == TypeKind::Class
            && cast != TokenKind::KW_CONST_CAST
            && cast != TokenKind::KW_REINTERPET_CAST
        {
            return self.explicit_class_conversion(expr, operand, target, goal, scope);
        }
        let source_type = source.r#type.get().must();
        let from = if source_type.kind == TypeKind::Class {
            source_type
        } else {
            crate::compat::cpp_try!(self.decayed(source))
        };
        if self.c_source_.get() && IsNullptrType(goal) && !IsNullptrType(from) {
            self.note_c_null_constant(operand)?;
        }
        if IsMemberPointer(goal)
            && cast != TokenKind::KW_CONST_CAST
            && cast != TokenKind::KW_REINTERPET_CAST
            && (!c_style
                || crate::compat::cpp_try!(self.static_member_pointer_cast(source, from, goal)))
        {
            return self.member_pointer_cast(expr, source, from, goal, c_style);
        }
        let mut conversion = ConversionDraft::zeroed();
        if cast != TokenKind::KW_CONST_CAST
            && cast != TokenKind::KW_REINTERPET_CAST
            && crate::compat::cpp_try!(self.conversions().implicit(
                &Self::operand_of(source),
                goal,
                true,
                &mut conversion,
            ))
        {
            self.expression_scope_.set(scope);
            conversion.c_array_extension = CArrayPointerExtension::None;
            crate::compat::cpp_try!(self.check_conversion_access(
                DraftView::from_ref(source),
                &conversion,
                expr.location,
                !c_style,
            ));
            crate::compat::cpp_try!(self.record_conversion(source, &conversion));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr,
                Some(goal),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        if cast != TokenKind::KW_CONST_CAST
            && cast != TokenKind::KW_REINTERPET_CAST
            && ClassOfRef(source_type).is_some()
            && crate::compat::cpp_try!(self.user_conversion(
                DraftView::from_ref(source),
                goal,
                &mut conversion,
                true,
            ))
        {
            self.expression_scope_.set(scope);
            crate::compat::cpp_try!(self.apply_user_conversion(
                DraftView::from_ref(source),
                &mut conversion,
                expr.location,
            ));
            if conversion
                .constructor
                .is_some_and(|constructor| constructor.is_consteval().get())
            {
                crate::compat::cpp_try!(self.check_immediate_conversion(operand, &conversion));
            }
            crate::compat::cpp_try!(self.record_conversion(source, &conversion));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr,
                Some(goal),
                ValueCategory::PRValue,
            ));
            return Ok(Some(facts.as_ref()));
        }
        let mut allowed = false;
        let mut hierarchy = 0;
        if cast != TokenKind::KW_CONST_CAST && cast != TokenKind::KW_REINTERPET_CAST {
            if goal.kind == TypeKind::Enum
                && (IsIntegralType(from) || from.kind == TypeKind::Enum || IsFloating(from))
                || IsScopedEnumeration(from) && (IsIntegralType(goal) || IsFloating(goal))
            {
                allowed = true;
            } else if IsPointer(from) && IsPointer(goal) {
                let pf = from.element_type().must();
                let pg = goal.element_type().must();
                let cv_ok = constness
                    || !ConversionRules::<AnalyzerFailure>::casts_away_constness(from, goal);
                if IsVoid(pf) && pg.kind != TypeKind::Function && cv_ok {
                    allowed = true;
                } else if let (Some(cf), Some(cg)) = (ClassOfRef(pf), ClassOfRef(pg))
                    && crate::compat::cpp_try!(self.conversions().is_base_of(Some(cf), Some(cg)))
                    && cv_ok
                {
                    self.expression_scope_.set(scope);
                    if !crate::compat::cpp_try!(
                        self.downcast_base(cf, cg, !c_style, expr.location,)
                    ) {
                        return Ok(None);
                    }
                    allowed = true;
                    hierarchy = kDerivedCast;
                } else if constness
                    && let (Some(cf), Some(cg)) = (ClassOfRef(pf), ClassOfRef(pg))
                    && crate::compat::cpp_try!(self.conversions().is_base_of(Some(cg), Some(cf)))
                {
                    if !crate::compat::cpp_try!(self.upcast_base(cf, cg, false, expr.location)) {
                        return Ok(None);
                    }
                    allowed = true;
                    hierarchy = kBaseCast;
                }
            }
        }
        if !allowed && constness && ConversionRules::<AnalyzerFailure>::const_castable(from, goal) {
            allowed = true;
        }
        if !allowed && reinterpret {
            allowed = crate::compat::cpp_try!(self.can_reinterpret_type(from, goal, constness));
        }
        if !allowed {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"invalid explicit conversion"),
                false,
            ));
            return Ok(None);
        }
        let mut carrier = ConversionDraft::zeroed();
        carrier.target = Some(goal);
        carrier.result = Some(goal);
        carrier.rank = ConversionRank::Conversion;
        crate::compat::cpp_try!(self.record_conversion(source, &carrier));
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr, Some(goal), ValueCategory::PRValue,));
        facts.as_ref().or_flags(hierarchy);
        Ok(Some(facts.as_ref()))
    }

    fn can_reinterpret_type(
        &self,
        from: &'a Type,
        goal: &'a Type,
        constness: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut width = IntegralKind::new(0, false, false, false);
        IntegralKindOf(goal, &mut width);
        let allowed = if (IsPointer(from) && IsPointer(goal))
            || (IsMemberPointer(from)
                && IsMemberPointer(goal)
                && (from.element_type().must().kind == TypeKind::Function)
                    == (goal.element_type().must().kind == TypeKind::Function))
        {
            constness || !ConversionRules::<AnalyzerFailure>::casts_away_constness(from, goal)
        } else if IsPointer(from)
            && if self.c_source_.get() {
                IsIntegralOrUnscopedEnum(goal)
            } else {
                IsIntegralType(goal)
                    && width.bits >= u32::from(self.types_.layout().pointer_bytes) * 8
            }
            || !self.c_source_.get()
                && from.kind == TypeKind::Fundamental
                && from.fundamental == FundamentalType::NullptrT
                && IsIntegralType(goal)
            || IsIntegralOrUnscopedEnum(from) && IsPointer(goal)
            || ptr::eq(from, goal)
        {
            true
        } else {
            crate::compat::cpp_try!(self.vector_reinterpretation(from, goal))
        };

        Ok(allowed)
    }

    fn explicit_class_conversion(
        &self,
        expr: Node<'a, Expr>,
        operand: Node<'a, Expr>,
        target: &'a Type,
        goal: &'a Type,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::declaration_records_h::ConstructionKind;

        let class = goal.entity.get_as::<ClassEntity>().must();
        if !crate::compat::cpp_try!(self.require_complete(Some(class))) || class.scope.is_null() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(c"a cast to an incomplete class type"),
                true,
            ));
            return Ok(None);
        }
        if !crate::compat::cpp_try!(self.check_abstract_object(Some(goal), expr.location)) {
            return Ok(None);
        }
        self.expression_scope_.set(scope);
        let constructor = if crate::compat::cpp_try!(self.same_class_source(class, operand)) {
            crate::compat::cpp_try!(self.copy_initialization(
                (Some(class), operand),
                ConstructionKind::Direct,
                expr.location,
                false,
                None,
                true,
            ))
        } else {
            crate::compat::cpp_try!(self.direct_initialization(
                class,
                &[Some(operand)],
                expr.location,
                true,
            ))
        };
        if self.failed() {
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr,
            Some(target),
            ValueCategory::PRValue,
        ));
        facts.set_link(|f| &f.entity, constructor.map(ArenaNode::upcast));
        Ok(Some(facts.as_ref()))
    }

    fn explicit_reference_conversion(
        &self,
        expr: Node<'a, Expr>,
        operand: Node<'a, Expr>,
        source: &'a ExprFacts,
        scope: Option<ArenaNode<'a, Scope>>,
        cast: ReferenceCast<'a>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        use super::super::expression_facts_h::{kBaseCast, kDerivedCast, kReferenceCast};
        let ReferenceCast {
            target,
            cast,
            c_style,
            reinterpret,
            constness,
        } = cast;
        let referenced_type = target.element_type().must();
        let rvalue = target.kind == TypeKind::RValueReference;
        let glvalue_cast = rvalue || source.category() == ValueCategory::LValue;
        let source_type = source.r#type.get().must();
        let from_pointer = crate::compat::cpp_try!(self.types_.pointer(source_type));
        let to_pointer = crate::compat::cpp_try!(self.types_.pointer(referenced_type));
        let keeps_const =
            !ConversionRules::<AnalyzerFailure>::casts_away_constness(from_pointer, to_pointer);
        let static_kind = cast != TokenKind::KW_CONST_CAST && cast != TokenKind::KW_REINTERPET_CAST;
        let const_operand = source.category() != ValueCategory::PRValue
            || (rvalue
                && (ClassOfRef(source_type).is_some() || source_type.kind == TypeKind::Array));
        let mut allowed = glvalue_cast
            && const_operand
            && constness
            && ConversionRules::<AnalyzerFailure>::const_castable(from_pointer, to_pointer);
        let mut hierarchy = 0;
        let mut conversion = ConversionDraft::zeroed();
        let mut converted = false;
        if !allowed && static_kind {
            let related = crate::compat::cpp_try!(
                self.conversions()
                    .reference_related(referenced_type, source_type)
            ) || crate::compat::cpp_try!(
                self.conversions()
                    .reference_related(source_type, referenced_type)
            );
            allowed = glvalue_cast && related && (keeps_const || constness);
            let from_class = if allowed {
                ClassOfRef(source_type)
            } else {
                None
            };
            let to_class = if allowed {
                ClassOfRef(referenced_type)
            } else {
                None
            };
            if let (Some(from_class), Some(to_class)) = (from_class, to_class)
                && !ptr::eq(from_class, to_class)
            {
                hierarchy = if crate::compat::cpp_try!(
                    self.conversions()
                        .is_base_of(Some(to_class), Some(from_class))
                ) {
                    kBaseCast
                } else {
                    kDerivedCast
                };
            }
            self.expression_scope_.set(scope);
            if let (Some(from_class), Some(to_class)) = (from_class, to_class)
                && ((hierarchy == kDerivedCast
                    && !crate::compat::cpp_try!(self.downcast_base(
                        from_class,
                        to_class,
                        !c_style,
                        expr.location,
                    )))
                    || (hierarchy == kBaseCast
                        && !crate::compat::cpp_try!(self.upcast_base(
                            from_class,
                            to_class,
                            !c_style,
                            expr.location,
                        ))))
            {
                return Ok(None);
            }
            if !allowed
                && (crate::compat::cpp_try!(self.conversions().implicit(
                    &Self::operand_of(source),
                    target,
                    true,
                    &mut conversion,
                )) || crate::compat::cpp_try!(self.user_conversion(
                    DraftView::from_ref(source),
                    target,
                    &mut conversion,
                    true,
                )))
            {
                self.expression_scope_.set(scope);
                if conversion.constructor.is_some() {
                    crate::compat::cpp_try!(self.apply_user_conversion(
                        DraftView::from_ref(source),
                        &mut conversion,
                        expr.location,
                    ));
                }
                if conversion
                    .constructor
                    .is_some_and(|constructor| constructor.is_consteval().get())
                {
                    crate::compat::cpp_try!(self.check_immediate_conversion(operand, &conversion));
                }
                crate::compat::cpp_try!(self.check_conversion_access(
                    DraftView::from_ref(source),
                    &conversion,
                    expr.location,
                    !c_style,
                ));
                if self.failed() {
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.record_conversion(source, &conversion));
                allowed = true;
                converted = true;
            }
        }
        if !allowed && reinterpret {
            allowed = source.category() != ValueCategory::PRValue
                && glvalue_cast
                && (keeps_const || constness);
        }
        if !allowed {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                Message::new(if glvalue_cast {
                    c"invalid cast to a reference type"
                } else {
                    c"cast of an rvalue to an lvalue reference"
                }),
                false,
            ));
            return Ok(None);
        }
        if static_kind && rvalue && source.flags() & kBitField != 0 {
            conversion.form = ConversionForm::Reference;
            conversion.rank = ConversionRank::Exact;
            conversion.first = LvalueTransform::LvalueToRvalue;
            conversion.target = Some(target);
            conversion.result = Some(referenced_type);
            conversion.temporary = true;
            conversion.rvalue_reference = true;
            crate::compat::cpp_try!(self.record_conversion(source, &conversion));
            converted = true;
        }
        crate::compat::cpp_try!(self.odr_use_constants(operand, converted.then_some(&conversion)));
        let category = if !rvalue || referenced_type.kind == TypeKind::Function {
            ValueCategory::LValue
        } else {
            ValueCategory::XValue
        };
        let facts =
            crate::compat::cpp_try!(self.new_facts_node(expr, Some(referenced_type), category,));
        facts.as_ref().or_flags(kReferenceCast | hierarchy);
        facts.set_link_graph(|f| &f.entity, source.entity.handle());
        facts.set_tagged_p2(|f| &f.data, Some(target));
        Ok(Some(facts.as_ref()))
    }

    pub(in super::super) fn binary_chain(
        &self,
        expr: Node<'a, BinaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let base = self.binary_spine_.len();
        let mut node: Option<Node<'a, Expr>> = Some(expr.upcast());
        while let Some(current) = node
            && current.kind == ExprKind::Binary
        {
            let bin = current.cast::<BinaryExpr>();
            crate::compat::cpp_try!(self.binary_spine_.push(bin));
            node = bin.get().left.get();
        }
        let uses = self.names_.dependent_uses();
        let mut result = crate::compat::cpp_try!(self.typed(node, scope));
        let mut i = self.binary_spine_.len();
        while result.is_some() && i > base {
            i -= 1;
            let current = self.binary_spine_.at(i);
            result = crate::compat::cpp_try!(self.combine(current, scope));
            if let Some(result_facts) = result
                && self.names_.dependent_uses() != uses
            {
                result_facts.or_flags(kDependentUse);
            }
        }
        self.binary_spine_.truncate(base);
        Ok(result)
    }
    #[inline(never)]
    pub(in super::super) fn combine(
        &self,
        expr: Node<'a, BinaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let mut left = left_expr.get().facts.get().must();
        if expr_ref.op == TokenKind::OP_DOTSTAR {
            let right = crate::compat::cpp_try!(self.typed_value(expr_ref.right.get(), scope));
            return if let Some(right) = right {
                self.member_pointer_access(expr, left, right)
            } else {
                Ok(None)
            };
        }
        if crate::compat::cpp_try!(self.typed(expr_ref.right.get(), scope)).is_none() {
            return Ok(None);
        }
        let right_expr = expr_ref.right.get().must();
        let overloaded = if MayOverload(left_expr) || MayOverload(right_expr) {
            crate::compat::cpp_try!(self.binary_operator(expr, scope))
        } else {
            None
        };
        if overloaded.is_some() {
            return Ok(overloaded);
        }
        if self.failed() {
            return Ok(None);
        }
        left = left_expr.get().facts.get().must();
        match expr_ref.op {
            TokenKind::OP_COMMA => {
                if !crate::compat::cpp_try!(self.check_resolved(left_expr)) {
                    return Ok(None);
                }
                if !crate::compat::cpp_try!(self.check_resolved(right_expr)) {
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.potential_use(left_expr, None, true));
                crate::compat::cpp_try!(
                    self.check_temporary_destruction(Some(left), left_expr.location)
                );
                let right = right_expr.get().facts.get().must();
                if self.c_source_.get() {
                    let result = crate::compat::cpp_try!(self.decayed(right));
                    if !IsVoid(result) {
                        crate::compat::cpp_try!(self.convert_operand(right_expr, result));
                    }
                    return Ok(Some(
                        crate::compat::cpp_try!(self.new_facts_node(
                            expr.upcast(),
                            Some(result),
                            ValueCategory::PRValue,
                        ))
                        .as_ref(),
                    ));
                }
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    right.r#type.get(),
                    right.category(),
                ));
                facts.as_ref().set_flags(right.flags() & kBitField);
                facts
                    .as_ref()
                    .set_potential_result(right.potential_result());
                return Ok(Some(facts.as_ref()));
            }
            TokenKind::OP_LAND | TokenKind::OP_LOR => {
                if !crate::compat::cpp_try!(self.check_resolved(left_expr)) {
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.convert_to_bool(left_expr));
                if !crate::compat::cpp_try!(self.check_resolved(right_expr)) {
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.convert_to_bool(right_expr));
                let bool_ty = self.types_.fundamental_ref(if self.c_source_.get() {
                    FundamentalType::Int
                } else {
                    FundamentalType::Bool
                });
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        bool_ty,
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ));
            }
            TokenKind::OP_ARROWSTAR => {
                if !crate::compat::cpp_try!(self.check_resolved(right_expr)) {
                    return Ok(None);
                }
                return self.member_pointer_access(expr, left, right_expr.get().facts.get().must());
            }
            _ => {}
        }
        if !crate::compat::cpp_try!(self.check_resolved(left_expr)) {
            return Ok(None);
        }
        if !crate::compat::cpp_try!(self.check_resolved(right_expr)) {
            return Ok(None);
        }
        let right = right_expr.get().facts.get().must();
        if expr_ref.op == TokenKind::OP_SPACESHIP {
            return self.three_way_comparison(expr, scope);
        }
        if IsComparison(expr_ref.op) {
            self.comparison(expr, left, right)
        } else {
            self.arithmetic(expr, left, right)
        }
    }
    #[inline(never)]
    pub(in super::super) fn arithmetic(
        &self,
        expr: Node<'a, BinaryExpr>,
        left: &'a ExprFacts,
        right: &'a ExprFacts,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let right_expr = expr_ref.right.get().must();
        let op = expr_ref.op;
        let lt = crate::compat::cpp_try!(self.decayed(left));
        let rt = crate::compat::cpp_try!(self.decayed(right));
        if IsVoid(lt) || IsVoid(rt) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"operand of type void"),
                false,
            ));
            return Ok(None);
        }
        if op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS {
            let lp = IsArithmeticPointer(lt, self.c_source_.get());
            let rp = IsArithmeticPointer(rt, self.c_source_.get());
            if lp || rp {
                if op == TokenKind::OP_MINUS && lp && rp {
                    let left_element = lt.element_type().must().unqualified_type();
                    let right_element = rt.element_type().must().unqualified_type();
                    let location = expr_ref.base_.location;
                    if (IsVoid(left_element) || left_element.kind == TypeKind::Function)
                        && !self.complete_pointee(lt, location)?
                    {
                        return Ok(None);
                    }
                    let rules = self.conversions();
                    if !ptr::eq(left_element, right_element)
                        && !(self.c_source_.get()
                            && rules.c_type_compatible(left_element, right_element, false)?)
                    {
                        if !self.c_source_.get()
                            || !rules.c_compatible_array_pointees(left_element, right_element)?
                        {
                            Self::substitution_error(
                                self,
                                location,
                                Message::new(c"subtraction of pointers to different types"),
                                false,
                            )?;
                            return Ok(None);
                        }
                        if !self.c23_.get()
                            && !Self::check_c_array_pointer_extension(
                                self,
                                CArrayPointerExtension::C23Qualification,
                                location,
                            )?
                        {
                            return Ok(None);
                        }
                    }
                    crate::compat::cpp_try!(self.convert_operand(left_expr, lt));
                    crate::compat::cpp_try!(self.convert_operand(right_expr, rt));
                    return Ok(Some(
                        crate::compat::cpp_try!(self.new_facts_node(
                            expr.upcast(),
                            self.types_.fundamental_ref(FundamentalType::LongInt),
                            ValueCategory::PRValue,
                        ))
                        .as_ref(),
                    ));
                }
                let pointer = if lp { lt } else { rt };
                let index = if lp { right_expr } else { left_expr };
                let index_type = if lp { rt } else { lt };
                if (rp && op == TokenKind::OP_MINUS)
                    || (lp && rp)
                    || !IsIntegralOrUnscopedEnum(index_type)
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr_ref.base_.location,
                        Message::new(c"invalid operands to pointer arithmetic"),
                        false,
                    ));
                    return Ok(None);
                }
                if !crate::compat::cpp_try!(self.complete_pointee(pointer, expr_ref.base_.location))
                {
                    return Ok(None);
                }
                crate::compat::cpp_try!(
                    self.convert_operand(if lp { left_expr } else { right_expr }, pointer,)
                );
                crate::compat::cpp_try!(self.convert_operand(index, self.promoted(index_type)));
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(pointer),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ));
            }
        }
        let integral_only = op == TokenKind::OP_MOD
            || op == TokenKind::OP_LSHIFT
            || op == TokenKind::OP_RSHIFT
            || op == TokenKind::OP_AMP
            || op == TokenKind::OP_BOR
            || op == TokenKind::OP_XOR;
        if lt.unqualified_type().kind == TypeKind::Vector
            || rt.unqualified_type().kind == TypeKind::Vector
        {
            return self.vector_arithmetic(expr, lt, rt, integral_only);
        }
        if !integral_only && (IsComplex(lt) || IsComplex(rt)) {
            return self.complex_arithmetic(expr, lt, rt);
        }
        let lok = if integral_only {
            IsIntegralOrUnscopedEnum(lt)
        } else {
            IsArithmetic(lt) || IsIntegralOrUnscopedEnum(lt)
        };
        let rok = if integral_only {
            IsIntegralOrUnscopedEnum(rt)
        } else {
            IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt)
        };
        if !lok || !rok {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid operands to a binary operator"),
                false,
            ));
            return Ok(None);
        }
        if op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT {
            let ty = self.promoted(self.field_promoted(left, lt));
            crate::compat::cpp_try!(self.convert_operand(left_expr, ty));
            crate::compat::cpp_try!(
                self.convert_operand(right_expr, self.promoted(self.field_promoted(right, rt)),)
            );
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        let ty = crate::compat::cpp_try!(self.usual_arithmetic(
            self.field_promoted(left, lt),
            self.field_promoted(right, rt),
        ));
        crate::compat::cpp_try!(self.convert_operand(left_expr, ty));
        crate::compat::cpp_try!(self.convert_operand(right_expr, ty));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
    #[inline(never)]
    pub(in super::super) fn vector_arithmetic(
        &self,
        expr: Node<'a, BinaryExpr>,
        lt: &'a Type,
        rt: &'a Type,
        integral_only: bool,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let right_expr = expr_ref.right.get().must();
        let left_vector = lt.unqualified_type().kind == TypeKind::Vector;
        let vector = if left_vector {
            lt.unqualified_type()
        } else {
            rt.unqualified_type()
        };
        let other = if left_vector {
            rt.unqualified_type()
        } else {
            lt.unqualified_type()
        };
        let lane = vector.element_type().must().unqualified_type();
        if !vector.owner.is_null()
            || (!ptr::eq(other, vector)
                && (other.kind == TypeKind::Vector
                    || !(IsArithmetic(other) || IsIntegralOrUnscopedEnum(other))))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"arithmetic on vectors of different types"),
                false,
            ));
            return Ok(None);
        }
        if (integral_only && !IsIntegralType(lane))
            || (lane.kind == TypeKind::Fundamental && lane.fundamental == FundamentalType::Bool)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid operands to a binary operator"),
                false,
            ));
            return Ok(None);
        }
        let count = left_vector
            && (expr_ref.op == TokenKind::OP_LSHIFT || expr_ref.op == TokenKind::OP_RSHIFT);
        if !ptr::eq(other, vector)
            && !count
            && !crate::compat::cpp_try!(self.scalar_splats(
                if left_vector { right_expr } else { left_expr },
                other,
                lane,
            ))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(
                    c"a scalar operand that does not convert to the vector's lanes without truncation"
                ),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_operand(
            left_expr,
            if left_vector || ptr::eq(other, vector) {
                vector
            } else {
                lane
            },
        ));
        crate::compat::cpp_try!(self.convert_operand(
            right_expr,
            if !left_vector || ptr::eq(other, vector) {
                vector
            } else {
                lane
            },
        ));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(vector),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
    #[inline(never)]
    pub(in super::super) fn complex_arithmetic(
        &self,
        expr: Node<'a, BinaryExpr>,
        lt: &'a Type,
        rt: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let right_expr = expr_ref.right.get().must();
        let lok = IsComplex(lt) || IsArithmetic(lt) || IsIntegralOrUnscopedEnum(lt);
        let rok = IsComplex(rt) || IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt);
        if !lok || !rok {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid operands to a binary operator"),
                false,
            ));
            return Ok(None);
        }
        let ty = crate::compat::cpp_try!(self.usual_arithmetic(lt, rt));
        crate::compat::cpp_try!(self.convert_operand(
            left_expr,
            if IsComplex(lt) {
                ty
            } else {
                ty.element_type().must()
            },
        ));
        crate::compat::cpp_try!(self.convert_operand(
            right_expr,
            if IsComplex(rt) {
                ty
            } else {
                ty.element_type().must()
            },
        ));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
}
pub(super) fn IntegerRank(ty: FundamentalType) -> u32 {
    match ty {
        FundamentalType::Bool => 1,
        FundamentalType::Char
        | FundamentalType::SignedChar
        | FundamentalType::UnsignedChar
        | FundamentalType::Char8T => 2,
        FundamentalType::ShortInt
        | FundamentalType::UnsignedShortInt
        | FundamentalType::Char16T => 3,
        FundamentalType::Int
        | FundamentalType::UnsignedInt
        | FundamentalType::Char32T
        | FundamentalType::WcharT => 4,
        FundamentalType::LongInt | FundamentalType::UnsignedLongInt => 5,
        FundamentalType::LongLongInt | FundamentalType::UnsignedLongLongInt => 6,
        _ => 7,
    }
}
pub(super) fn IntegerOrder(a: &Type, ak: &IntegralKind, b: &Type, bk: &IntegralKind) -> i32 {
    let ar = IntegerRank(a.fundamental);
    let br = IntegerRank(b.fundamental);
    if ak.is_signed == bk.is_signed {
        return if ar == br {
            0
        } else if ar > br {
            1
        } else {
            -1
        };
    }
    if !ak.is_signed {
        return if ar >= br { 1 } else { -1 };
    }
    if br >= ar { -1 } else { 1 }
}
pub(super) fn FloatingRank(ty: FundamentalType, precision: &mut u32) -> u32 {
    let (p, rank) = match ty {
        FundamentalType::BFloat16 => (8, 1),
        FundamentalType::Float16 | FundamentalType::StorageHalf => (11, 2),
        FundamentalType::Float | FundamentalType::Float32 => (24, 3),
        FundamentalType::Double | FundamentalType::Float64 | FundamentalType::Float32x => (53, 4),
        FundamentalType::LongDouble | FundamentalType::Float64x => (64, 5),
        _ => (113, 6),
    };
    *precision = p;
    rank
}
pub(super) fn ExactIn(value: LongDouble, precision: u32) -> bool {
    use std::cmp::Ordering::{Equal, Greater};
    let zero = LongDouble::from_unsigned(0);
    if value.compare(value).is_none() || value.compare(zero) == Some(Equal) || precision >= 64 {
        return true;
    }
    if precision == 24 {
        return LongDouble::from_float(value.to_float()).compare(value) == Some(Equal);
    }
    if precision == 53 {
        return LongDouble::from_double(value.to_double()).compare(value) == Some(Equal);
    }
    if value.abs().compare(LongDouble::from_unsigned(65504)) == Some(Greater) {
        return false;
    }
    let mut exponent = 0;
    value.frexp(&mut exponent);
    let quantum = if exponent - 1 < -14 {
        -24
    } else {
        exponent - 1 - 10
    };
    let scaled = value.ldexp(-quantum);
    scaled.compare(scaled.floor()) == Some(Equal)
}
impl<'a> Analyzer<'a> {
    pub(in super::super) fn scalar_splats(
        &self,
        scalar: Node<'a, Expr>,
        mut ty: &'a Type,
        mut lane: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        ty = ty.unqualified_type();
        lane = lane.unqualified_type();
        if !self.semantic()
            || ty.kind != TypeKind::Fundamental
            || lane.kind != TypeKind::Fundamental
        {
            return Ok(ty.kind == TypeKind::Fundamental || ty.kind != TypeKind::Enum);
        }
        let mut lk = IntegralKind::new(0, false, false, false);
        let mut sk = IntegralKind::new(0, false, false, false);
        let lane_integral = IntegralKindOf(lane, &mut lk);
        let scalar_integral = IntegralKindOf(ty, &mut sk);
        let mut lane_precision = 0;
        let mut scalar_precision = 0;
        if lane_integral && scalar_integral {
            let order = IntegerOrder(lane, &lk, ty, &sk);
            if order == 0 {
                return Ok(true);
            }
            let mut value = Constant::zero();
            if !crate::compat::cpp_try!(self.constant_value(Some(scalar), None, &mut value, false))
            {
                return Ok(order > 0);
            }
            let mut bits = 0;
            if sk.is_signed && (value.bits as i64) < 0 {
                let magnitude = !value.bits;
                bits = 1;
                let mut v = magnitude;
                while v != 0 {
                    bits += 1;
                    v >>= 1;
                }
            } else {
                let mut v = value.bits;
                while v != 0 {
                    bits += 1;
                    v >>= 1;
                }
            }
            if order < 0 && lk.bits < bits {
                return Ok(false);
            }
            return Ok(!(sk.is_signed != lk.is_signed && bits > lk.bits));
        }
        if lane_integral {
            return Ok(FundamentalTypeSize(lane.fundamental) == FundamentalTypeSize(ty.fundamental));
        }
        let lane_rank = FloatingRank(lane.fundamental, &mut lane_precision);
        if scalar_integral {
            let mut value = Constant::zero();
            if !crate::compat::cpp_try!(self.constant_value(Some(scalar), None, &mut value, false))
            {
                return Ok(sk.bits <= lane_precision);
            }
            let exact = if sk.is_signed {
                LongDouble::from_signed(value.bits as i64)
            } else {
                LongDouble::from_unsigned(value.bits)
            };
            return Ok(ExactIn(exact, lane_precision));
        }
        let scalar_rank = FloatingRank(ty.fundamental, &mut scalar_precision);
        let mut value = LongDouble::from_unsigned(0);
        if !crate::compat::cpp_try!(self.floating_constant(Some(scalar), None, &mut value)) {
            return Ok(scalar_rank <= lane_rank);
        }
        Ok(ExactIn(value, lane_precision))
    }
    #[inline(never)]
    pub(in super::super) fn comparison(
        &self,
        expr: Node<'a, BinaryExpr>,
        left: &'a ExprFacts,
        right: &'a ExprFacts,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let right_expr = expr_ref.right.get().must();
        let boolean = self
            .types_
            .fundamental_ref(if self.c_source_.get() {
                FundamentalType::Int
            } else {
                FundamentalType::Bool
            })
            .must();
        let lt = crate::compat::cpp_try!(self.decayed(left));
        let rt = crate::compat::cpp_try!(self.decayed(right));
        let equality = expr_ref.op == TokenKind::OP_EQ || expr_ref.op == TokenKind::OP_NE;
        if (IsComplex(lt) && (IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt) || IsComplex(rt)))
            || (IsComplex(rt) && (IsArithmetic(lt) || IsIntegralOrUnscopedEnum(lt)))
        {
            if !equality {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"an ordering comparison of complex values"),
                    false,
                ));
                return Ok(None);
            }
            let ty = crate::compat::cpp_try!(self.usual_arithmetic(lt, rt));
            crate::compat::cpp_try!(self.convert_operand(left_expr, ty));
            crate::compat::cpp_try!(self.convert_operand(right_expr, ty));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(boolean),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if (IsArithmetic(lt) || IsIntegralOrUnscopedEnum(lt))
            && (IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt))
        {
            let ty = crate::compat::cpp_try!(self.usual_arithmetic(
                self.field_promoted(left, lt),
                self.field_promoted(right, rt),
            ));
            crate::compat::cpp_try!(self.convert_operand(left_expr, ty));
            crate::compat::cpp_try!(self.convert_operand(right_expr, ty));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(boolean),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if lt.unqualified_type().kind == TypeKind::Vector
            || rt.unqualified_type().kind == TypeKind::Vector
        {
            let left_vector = lt.unqualified_type().kind == TypeKind::Vector;
            let vector = if left_vector {
                lt.unqualified_type()
            } else {
                rt.unqualified_type()
            };
            let other = if left_vector {
                rt.unqualified_type()
            } else {
                lt.unqualified_type()
            };
            if !vector.owner.is_null()
                || (!ptr::eq(other, vector)
                    && (other.kind == TypeKind::Vector
                        || !(IsArithmetic(other) || IsIntegralOrUnscopedEnum(other))))
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"comparison of vectors of different types"),
                    false,
                ));
                return Ok(None);
            }
            let lane_type = vector.element_type().must();
            if !ptr::eq(other, vector)
                && !crate::compat::cpp_try!(self.scalar_splats(
                    if left_vector { right_expr } else { left_expr },
                    other,
                    lane_type,
                ))
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(
                        c"a scalar operand that does not convert to the vector's lanes without truncation"
                    ),
                    false,
                ));
                return Ok(None);
            }
            let lane_unqualified = lane_type.unqualified_type();
            crate::compat::cpp_try!(self.convert_operand(
                left_expr,
                if left_vector || ptr::eq(other, vector) {
                    vector
                } else {
                    lane_unqualified
                },
            ));
            crate::compat::cpp_try!(self.convert_operand(
                right_expr,
                if !left_vector || ptr::eq(other, vector) {
                    vector
                } else {
                    lane_unqualified
                },
            ));
            let lane = lane_unqualified.fundamental;
            let size = FundamentalTypeSize(lane);
            let truth = if lane == FundamentalType::Bool {
                FundamentalType::Bool
            } else {
                match size {
                    1 => FundamentalType::SignedChar,
                    2 => FundamentalType::ShortInt,
                    4 => FundamentalType::Int,
                    8 => FundamentalType::LongInt,
                    _ => FundamentalType::Int128,
                }
            };
            let truth = self.types_.fundamental_ref(truth).must();
            let ty = crate::compat::cpp_try!(self.types_.vector(truth, vector.bound, None, false));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if IsScopedEnumeration(lt) || IsScopedEnumeration(rt) {
            if !ptr::eq(lt, rt) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"comparison of a scoped enumeration with another type"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_operand(left_expr, lt));
            crate::compat::cpp_try!(self.convert_operand(right_expr, rt));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(boolean),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        let left_view = DraftView::from_ref(left);
        let right_view = DraftView::from_ref(right);
        let mut composite = self.composite_pointer_views(left_view, right_view, true)?;
        if composite.is_none()
            && self.c_source_.get()
            && equality
            && (((IsPointer(lt) || IsNullptrType(lt)) && self.note_c_null_constant(right_expr)?)
                || ((IsPointer(rt) || IsNullptrType(rt))
                    && self.note_c_null_constant(left_expr)?))
        {
            composite = self.composite_pointer_views(left_view, right_view, true)?;
        }
        let Some(composite) = composite.filter(|composite| {
            (IsPointer(composite) || IsMemberPointer(composite) || IsNullptrType(composite))
                && (equality
                    || !(IsMemberPointer(composite)
                        || IsNullptrType(composite)
                        || (self.c_source_.get() && (IsNullptrType(lt) || IsNullptrType(rt)))))
        }) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid operands to a comparison"),
                false,
            ));
            return Ok(None);
        };
        if self.c_source_.get()
            && !equality
            && !crate::compat::cpp_try!(self.check_c_pointer_order(
                lt,
                rt,
                composite,
                expr_ref.base_.location,
            ))
        {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.convert_operand(left_expr, composite));
        crate::compat::cpp_try!(self.convert_operand(right_expr, composite));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(boolean),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
    #[inline(never)]
    pub(in super::super) fn assignment(
        &self,
        expr: Node<'a, BinaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let left_expr = expr_ref.left.get().must();
        let right_expr = expr_ref.right.get().must();
        let Some(left) = crate::compat::cpp_try!(self.typed_value(Some(left_expr), scope)) else {
            return Ok(None);
        };
        crate::compat::cpp_try!(self.potential_use(left_expr, None, false));
        if let Some(braced) = right_expr.downcast::<BracedInitList>() {
            if let Some(left_ty) = left.r#type.get()
                && (left_ty.unqualified_type().kind == TypeKind::Class
                    || (expr_ref.op != TokenKind::OP_ASS
                        && left_ty.unqualified_type().kind == TypeKind::Enum))
            {
                crate::compat::cpp_try!(self.braced_argument(braced, scope));
                let overloaded = if self.failed() {
                    None
                } else {
                    crate::compat::cpp_try!(self.binary_operator(expr, scope))
                };
                if overloaded.is_some() {
                    return Ok(overloaded);
                }
                if self.failed() {
                    return Ok(None);
                }
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"no viable assignment operator for the braced-init-list"),
                    false,
                ));
                return Ok(None);
            }
            let left_ty = left.r#type.get().must();
            if expr_ref.op != TokenKind::OP_ASS || !(IsScalar(left_ty) || IsComplex(left_ty)) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    right_expr.location,
                    Message::new(c"assignment from a braced-init-list is not supported"),
                    false,
                ));
                return Ok(None);
            }
            if !self.modifiable_lvalue(left) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"assignment to something that is not a modifiable lvalue"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.list_initialize(
                braced,
                left_ty.unqualified_type(),
                scope,
                false,
            ));
            if self.failed() {
                return Ok(None);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(left_ty),
                ValueCategory::LValue,
            ));
            facts.as_ref().set_flags(left.flags() & kBitField);
            return Ok(Some(facts.as_ref()));
        }
        if crate::compat::cpp_try!(self.typed(Some(right_expr), scope)).is_none() {
            return Ok(None);
        }
        let overloaded =
            if !self.c_source_.get() && (MayOverload(left_expr) || MayOverload(right_expr)) {
                crate::compat::cpp_try!(self.binary_operator(expr, scope))
            } else {
                None
            };
        if overloaded.is_some() {
            return Ok(overloaded);
        }
        if self.failed() {
            return Ok(None);
        }
        let left = left_expr.get().facts.get().must();
        let left_ty = left.r#type.get().must();
        if !self.c_source_.get()
            && expr_ref.op == TokenKind::OP_ASS
            && left_ty.unqualified_type().kind == TypeKind::Class
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"no viable assignment operator for the class object"),
                false,
            ));
            return Ok(None);
        }
        if !self.modifiable_lvalue(left) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"assignment to something that is not a modifiable lvalue"),
                false,
            ));
            return Ok(None);
        }
        let ty = left_ty;
        if expr_ref.op == TokenKind::OP_ASS {
            if crate::compat::cpp_try!(self.convert_node(
                right_expr,
                ty.unqualified_type(),
                false,
                false,
            ))
            .is_none()
            {
                return Ok(None);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(if self.c_source_.get() {
                    ty.unqualified_type()
                } else {
                    ty
                }),
                if self.c_source_.get() {
                    ValueCategory::PRValue
                } else {
                    ValueCategory::LValue
                },
            ));
            facts.as_ref().set_flags(left.flags() & kBitField);
            return Ok(Some(facts.as_ref()));
        }
        self.compound_assignment(expr, expr_ref, left, right_expr, ty)
    }

    fn compound_assignment(
        &self,
        expr: Node<'a, BinaryExpr>,
        expr_ref: &'a BinaryExpr,
        left: &'a ExprFacts,
        right_expr: Node<'a, Expr>,
        ty: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if !crate::compat::cpp_try!(self.check_resolved(right_expr)) {
            return Ok(None);
        }
        let right = right_expr.get().facts.get().must();
        let op = super::super::token_kind_h::compound_operator(expr_ref.op);
        let rt = crate::compat::cpp_try!(self.decayed(right));
        let lt = ty.unqualified_type();
        let mut operation = lt;
        if (op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS)
            && IsArithmeticPointer(lt, self.c_source_.get())
        {
            if !IsIntegralOrUnscopedEnum(rt) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"invalid operands to a compound assignment"),
                    false,
                ));
                return Ok(None);
            }
            if !crate::compat::cpp_try!(self.complete_pointee(lt, expr_ref.base_.location)) {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_operand(right_expr, self.promoted(rt)));
        } else if op == TokenKind::OP_PLUS && IsBoolType(lt) && IsObjectPointer(rt) {
            if !crate::compat::cpp_try!(self.complete_pointee(rt, expr_ref.base_.location)) {
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_operand(right_expr, rt));
            operation = rt;
        } else if IsComplex(lt)
            && (op == TokenKind::OP_PLUS
                || op == TokenKind::OP_MINUS
                || op == TokenKind::OP_STAR
                || op == TokenKind::OP_DIV)
        {
            if !(IsComplex(rt) || IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt)) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"invalid operands to a compound assignment"),
                    false,
                ));
                return Ok(None);
            }
            let common = crate::compat::cpp_try!(self.usual_arithmetic(lt, rt));
            crate::compat::cpp_try!(self.convert_operand(
                right_expr,
                if IsComplex(rt) {
                    common
                } else {
                    common.element_type().must()
                },
            ));
            operation = common;
        } else if lt.kind == TypeKind::Vector {
            let integral_only = op == TokenKind::OP_MOD
                || op == TokenKind::OP_LSHIFT
                || op == TokenKind::OP_RSHIFT
                || op == TokenKind::OP_AMP
                || op == TokenKind::OP_BOR
                || op == TokenKind::OP_XOR;
            let lane = lt.element_type().must().unqualified_type();
            let other = rt.unqualified_type();
            if !lt.owner.is_null()
                || (integral_only && !IsIntegralType(lane))
                || (lane.kind == TypeKind::Fundamental && lane.fundamental == FundamentalType::Bool)
                || (!ptr::eq(other, lt)
                    && (other.kind == TypeKind::Vector
                        || !(IsArithmetic(other) || IsIntegralOrUnscopedEnum(other))
                        || (op != TokenKind::OP_LSHIFT
                            && op != TokenKind::OP_RSHIFT
                            && !crate::compat::cpp_try!(
                                self.scalar_splats(right_expr, other, lane)
                            ))))
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"invalid operands to a compound assignment"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(
                self.convert_operand(right_expr, if ptr::eq(other, lt) { lt } else { lane },)
            );
        } else {
            let integral_only = op == TokenKind::OP_MOD
                || op == TokenKind::OP_LSHIFT
                || op == TokenKind::OP_RSHIFT
                || op == TokenKind::OP_AMP
                || op == TokenKind::OP_BOR
                || op == TokenKind::OP_XOR;
            let lok = (self.c_source_.get() && lt.kind == TypeKind::Enum)
                || if integral_only {
                    IsIntegralType(lt)
                } else {
                    IsArithmetic(lt)
                };
            let rok = if integral_only {
                IsIntegralOrUnscopedEnum(rt)
            } else {
                IsArithmetic(rt) || IsIntegralOrUnscopedEnum(rt)
            };
            if !lok || !rok {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"invalid operands to a compound assignment"),
                    false,
                ));
                return Ok(None);
            }
            let shift = op == TokenKind::OP_LSHIFT || op == TokenKind::OP_RSHIFT;
            let promoted_left = self.field_promoted(left, lt);
            let common = if shift {
                self.promoted(rt)
            } else {
                crate::compat::cpp_try!(
                    self.usual_arithmetic(promoted_left, self.field_promoted(right, rt))
                )
            };
            crate::compat::cpp_try!(self.convert_operand(right_expr, common));
            operation = if shift {
                self.promoted(promoted_left)
            } else {
                common
            };
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(if self.c_source_.get() {
                ty.unqualified_type()
            } else {
                ty
            }),
            if self.c_source_.get() {
                ValueCategory::PRValue
            } else {
                ValueCategory::LValue
            },
        ));
        facts.as_ref().set_flags(left.flags() & kBitField);
        facts.set_tagged_p2(|f| &f.data, Some(operation));
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(in super::super) fn increment(
        &self,
        expr: Node<'a, UnaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let operand_expr = expr_ref.operand.get().must();
        if crate::compat::cpp_try!(self.typed_value(Some(operand_expr), scope)).is_none() {
            return Ok(None);
        }
        let overloaded = if MayOverload(operand_expr) {
            crate::compat::cpp_try!(self.unary_operator(
                expr,
                expr_ref.base_.kind == ExprKind::Postfix,
                scope,
            ))
        } else {
            None
        };
        if overloaded.is_some() {
            return Ok(overloaded);
        }
        if self.failed() {
            return Ok(None);
        }
        let operand = operand_expr.get().facts.get().must();
        crate::compat::cpp_try!(self.potential_use(operand_expr, None, false));
        if !self.modifiable_lvalue(operand) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(
                    c"increment or decrement of something that is not a modifiable lvalue"
                ),
                false,
            ));
            return Ok(None);
        }
        let ty = operand.r#type.get().must();
        let decrement = expr_ref.op == TokenKind::OP_DEC;
        let pointer = IsArithmeticPointer(ty, self.c_source_.get());
        if if IsBoolType(ty) {
            !self.c_source_.get() && decrement
        } else {
            !(IsArithmetic(ty)
                || pointer
                || IsComplex(ty)
                || (self.c_source_.get() && ty.unqualified_type().kind == TypeKind::Enum))
        } {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid operand of increment or decrement"),
                false,
            ));
            return Ok(None);
        }
        if pointer
            && !crate::compat::cpp_try!(
                self.complete_pointee(ty.unqualified_type(), expr_ref.base_.location)
            )
        {
            return Ok(None);
        }
        if expr_ref.base_.kind == ExprKind::Postfix {
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty.unqualified_type()),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(if self.c_source_.get() {
                ty.unqualified_type()
            } else {
                ty
            }),
            if self.c_source_.get() {
                ValueCategory::PRValue
            } else {
                ValueCategory::LValue
            },
        ));
        facts.as_ref().set_flags(operand.flags() & kBitField);
        Ok(Some(facts.as_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn subscript(
        &self,
        expr: Node<'a, SubscriptExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let base_expr = expr_ref.base.get().must();
        let index_expr = expr_ref.index.get().must();
        if let Some(braced) = index_expr.downcast::<BracedInitList>() {
            let Some(object) = crate::compat::cpp_try!(self.typed_value(Some(base_expr), scope))
            else {
                return Ok(None);
            };
            if object
                .r#type
                .get()
                .is_none_or(|ty| ty.unqualified_type().kind != TypeKind::Class)
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    index_expr.location,
                    Message::new(c"a braced-init-list subscript of no class object"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.braced_argument(braced, scope));
            let operands = [Some(base_expr), Some(index_expr)];
            let overloaded = if self.failed() {
                None
            } else {
                crate::compat::cpp_try!(self.overloaded_operator(
                    expr.upcast(),
                    TokenKind::OP_LSQUARE,
                    &operands,
                    false,
                    scope,
                ))
            };
            if overloaded.is_some() {
                return Ok(overloaded);
            }
            if !self.failed() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"no viable subscript operator for the braced-init-list"),
                    false,
                ));
            }
            return Ok(None);
        }
        let base = crate::compat::cpp_try!(self.typed_value(Some(base_expr), scope));
        let index = if base.is_some() {
            crate::compat::cpp_try!(self.typed_value(Some(index_expr), scope))
        } else {
            None
        };
        if index.is_none() {
            return Ok(None);
        }
        {
            let operands = [Some(base_expr), Some(index_expr)];
            let overloaded = crate::compat::cpp_try!(self.overloaded_operator(
                expr.upcast(),
                TokenKind::OP_LSQUARE,
                &operands,
                false,
                scope,
            ));
            if overloaded.is_some() {
                return Ok(overloaded);
            }
            if self.failed() {
                return Ok(None);
            }
        }
        let base = base_expr.get().facts.get().must();
        let index = index_expr.get().facts.get().must();
        let mut bt = crate::compat::cpp_try!(self.decayed(base));
        let mut it = crate::compat::cpp_try!(self.decayed(index));
        if bt.kind == TypeKind::Array {
            bt = crate::compat::cpp_try!(self.types_.pointer(bt.element_type().must()));
        }
        if it.kind == TypeKind::Array {
            it = crate::compat::cpp_try!(self.types_.pointer(it.element_type().must()));
        }
        let base_ty = base.r#type.get().must();
        let base_unqualified = base_ty.unqualified_type();
        if base_unqualified.kind == TypeKind::Vector
            && base_unqualified.owner.is_null()
            && IsIntegralOrUnscopedEnum(it)
        {
            crate::compat::cpp_try!(self.convert_operand(index_expr, self.promoted(it)));
            let lane = crate::compat::cpp_try!(
                self.types_
                    .qualified(base_unqualified.element_type().must(), base_ty.cv,)
            );
            let bits = lane.unqualified_type().fundamental == FundamentalType::Bool;
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(if bits { lane.unqualified_type() } else { lane }),
                    if base.category() == ValueCategory::LValue && !bits {
                        ValueCategory::LValue
                    } else {
                        ValueCategory::PRValue
                    },
                ))
                .as_ref(),
            ));
        }
        let mut commuted = false;
        if !IsObjectPointer(bt) && IsObjectPointer(it) {
            std::mem::swap(&mut bt, &mut it);
            commuted = true;
        }
        if !IsObjectPointer(bt) || IsVoid(bt.element_type().must()) || !IsIntegralOrUnscopedEnum(it)
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"invalid subscript operands"),
                false,
            ));
            return Ok(None);
        }
        let array = if commuted { index_expr } else { base_expr };
        let original = array.get().facts.get().must();
        let is_array = original.r#type.get().must().kind == TypeKind::Array;
        let potential = is_array && original.potential_result();
        if is_array && !self.conversions().array_decays(original.category()) {
            if !expr_ref.base_.quiet_c_extensions {
                crate::compat::cpp_try!(Self::require_c_extension(
                    self,
                    expr_ref.base_.location,
                    CEdition::C99,
                    c"subscripting a non-lvalue array requires C99",
                ));
            }
            let mut conversion = ConversionDraft::zeroed();
            conversion.form = ConversionForm::Standard;
            conversion.rank = ConversionRank::Exact;
            conversion.first = LvalueTransform::ArrayToPointer;
            conversion.target = Some(bt);
            conversion.result = Some(bt);
            if potential {
                crate::compat::cpp_try!(self.record_conversion(original, &conversion));
            } else {
                crate::compat::cpp_try!(self.finish_conversion(array, &mut conversion, true));
            }
        } else if potential {
            crate::compat::cpp_try!(self.potential_array_operand(array, bt));
        } else {
            crate::compat::cpp_try!(self.convert_operand(array, bt));
        }
        crate::compat::cpp_try!(self.convert_operand(
            if commuted { base_expr } else { index_expr },
            self.promoted(it),
        ));
        let category =
            if !self.c_source_.get() && is_array && original.category() != ValueCategory::LValue {
                ValueCategory::XValue
            } else {
                ValueCategory::LValue
            };
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            bt.element_type(),
            category,
        ));
        facts.as_ref().set_potential_result(potential);
        if commuted {
            facts.as_ref().or_flags(kCommuted);
        }
        Ok(Some(facts.as_ref()))
    }
}
