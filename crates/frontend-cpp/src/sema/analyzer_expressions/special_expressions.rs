use super::*;
impl<'a> Analyzer<'a> {
    pub(in super::super) fn destructor_access(
        &self,
        expr: Node<'a, MemberExpr>,
        object: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let member = expr_ref.member.get().must();
        let last = member.get().last_component();
        let qualified = member.qualified();
        if last.destructor_decltype {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(c"a destructor name outside the supported forms"),
            ));
        }
        let mut cls = ClassOfRef(object);
        let complete = cls.is_some()
            && crate::compat::cpp_try!(self.require_complete(cls))
            && cls.is_some_and(|c| !c.scope.is_null());
        let scalar_qualified = qualified && IsScalar(object);
        if qualified && !complete && !scalar_qualified {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(
                    c"a qualified destructor name for an object of no complete class type",
                ),
            ));
        }
        if qualified && !scalar_qualified {
            cls = crate::compat::cpp_try!(self.member_qualifier(member, cls.must(), scope,));
            if cls.is_none() {
                return Ok(None);
            }
        }
        let mut found = if scalar_qualified {
            crate::compat::cpp_try!(self.scalar_destructor_name(member, object, scope))
        } else {
            LookupResult::default()
        };
        if self.failed() {
            return Ok(None);
        }
        let last_ident = last.identifier().must();
        if complete {
            found = crate::compat::cpp_try!(self.names_.qualified(
                cls.must().scope.get().must(),
                last_ident,
                LookupFilter::Elaborated,
            ));
        }
        if !found.found() && !scalar_qualified {
            found = crate::compat::cpp_try!(self.names_.unqualified(
                scope.as_ref(),
                last_ident,
                LookupFilter::Elaborated,
            ));
        }
        let Some(found_binding) = found.binding.filter(|binding| {
            binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias
        }) else {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(c"the destructor name does not name a type"),
            ));
        };
        let mut named = found_binding.as_ref();
        if last.has_arguments {
            let specialized =
                crate::compat::cpp_try!(self.template_id_binding(found_binding, last, scope));
            if self.failed() {
                return Ok(None);
            }
            let Some(specialized) = specialized else {
                return Err(Self::error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"the destructor name's template-id names no class template"),
                ));
            };
            named = specialized.as_ref();
        }
        let target = if qualified && !scalar_qualified {
            cls.must().base.r#type.get().must()
        } else {
            object.unqualified_type()
        };
        if !qualified
            && !last.has_arguments
            && !ptr::eq(
                crate::compat::cpp_try!(self.binding_type(named, expr_ref.base_.location))
                    .must()
                    .unqualified_type(),
                target,
            )
        {
            let context = crate::compat::cpp_try!(self.names_.unqualified(
                scope.as_ref(),
                last_ident,
                LookupFilter::Elaborated,
            ));
            if let Some(binding) = context.binding
                && (binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias)
            {
                named = binding.as_ref();
            }
        }
        if !ptr::eq(
            crate::compat::cpp_try!(self.binding_type(named, expr_ref.base_.location))
                .must()
                .unqualified_type(),
            target,
        ) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"the destructor name does not name the object's type"),
                false,
            ));
            return Ok(None);
        }
        let Some(cls) = cls else {
            let void = self.types_.fundamental_ref(FundamentalType::Void).must();
            let ty = crate::compat::cpp_try!(self.types_.function(
                void,
                &[],
                false,
                0,
                RefQualifier::None,
            ));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            facts.as_ref().or_flags(kBoundMember | kPseudoDestructor);
            return Ok(Some(facts.as_ref()));
        };
        let Some(destructor) = cls.destructor.get() else {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(c"a class without a destructor"),
            ));
        };
        crate::compat::cpp_try!(self.check_not_deleted(destructor, expr_ref.base_.location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(destructor),
            Some(cls),
            Some(scope.as_ref()),
            expr_ref.base_.location,
            ClassOfRef(object),
        ));
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(destructor.base.r#type.get().must().canonical_type()),
            ValueCategory::PRValue,
        ));
        facts.set_link_graph(|f| &f.entity, cls.destructor.handle().map(GraphRef::upcast));
        facts.as_ref().or_flags(kBoundMember);
        Ok(Some(facts.as_ref()))
    }
    #[inline(never)]
    pub(in super::super) fn address_of(
        &self,
        expr: Node<'a, UnaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let operand = expr_ref.operand.get().must();
        let qualified_name = || {
            // Kind Id exactly, as the C++ tests (a concept-id shares the record).
            if operand.kind != ExprKind::Id {
                return None;
            }
            let id = operand.downcast::<IdExpr>()?;
            let name = id.get().name.get().must();
            name.qualified().then_some(name)
        };
        if let Some(name) = qualified_name()
            && !name.get().last_component().has_arguments
        {
            let last = name.get().last_component();
            let conversion = last.kind == NameComponentKind::Conversion;
            if last.kind != NameComponentKind::Identifier
                && last.kind != NameComponentKind::Operator
                && last.kind != NameComponentKind::LiteralOperator
                && !conversion
            {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"template and special member names are not supported here"),
                ));
            }
            let prefix = crate::compat::cpp_try!(self.name_prefix_of(name.get(), scope, false));
            if self.failed() {
                return Ok(None);
            }
            if let Some(class_scope) = prefix.scope.filter(|s| s.kind == ScopeKind::Class) {
                let class_scope = class_scope.get();
                let mut result = LookupResult::default();
                if conversion {
                    let cls = class_scope.entity.get_as::<ClassEntity>().must();
                    crate::compat::cpp_try!(self.require_complete(Some(cls)));
                    let target = if self.failed() {
                        None
                    } else {
                        crate::compat::cpp_try!(
                            self.type_id(last.conversion().must().get(), scope,)
                        )
                    };
                    result.functions = if let Some(target) = target {
                        crate::compat::cpp_try!(self.conversion_lookup(
                            cls,
                            target.canonical_type(),
                            name.location,
                        ))
                    } else {
                        None
                    };
                    let Some(functions) = result.functions else {
                        return Ok(None);
                    };
                    result.binding = functions.get_same_link(|f| &f.binding);
                } else {
                    crate::compat::cpp_try!(self.implicit_members_for(
                        class_scope,
                        Some(crate::compat::cpp_try!(self.name_key(last))),
                    ));
                    let key = crate::compat::cpp_try!(self.name_key(last));
                    result = crate::compat::cpp_try!(self.names_.qualified(
                        class_scope,
                        key,
                        LookupFilter::Ordinary,
                    ));
                }
                let Some(binding) = result.binding else {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        name.location,
                        Message::new(c"undeclared member"),
                        !class_scope
                            .entity
                            .handle()
                            .must()
                            .cast::<ClassEntity>()
                            .get()
                            .complete
                            .get(),
                    ));
                    return Ok(None);
                };
                if result.ambiguous {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        name.location,
                        Message::new(c"ambiguous member"),
                        false,
                    ));
                    return Ok(None);
                }
                let owner = prefix.entity.must().get().r#type.get().must();
                let naming = ClassOfRef(owner);
                let variable = || {
                    binding
                        .as_ref()
                        .entity
                        .handle()
                        .must()
                        .cast::<VariableEntity>()
                };
                if binding.kind == BindingKind::Variable && variable().get().member.get() {
                    let member = variable();
                    let member_ref = member.get();
                    let member_type = member_ref.base.r#type.get().must();
                    if member_type.is_reference() {
                        return Err(Self::error(
                            self,
                            name.location,
                            Message::new(c"pointer to member of reference type"),
                        ));
                    }
                    crate::compat::cpp_try!(Self::check_access(
                        self,
                        Some(binding.as_ref()),
                        naming,
                        naming,
                        Some(scope.as_ref()),
                        name.location,
                    ));
                    if self.failed() {
                        return Ok(None);
                    }
                    let inner = crate::compat::cpp_try!(self.new_facts_node(
                        operand,
                        Some(member_type),
                        ValueCategory::LValue,
                    ));
                    inner.set_link_graph(|f| &f.entity, Some(member.upcast()));
                    let ty = crate::compat::cpp_try!(
                        self.types_.member_pointer(
                            MemberClassOf(&member_ref.base)
                                .must()
                                .base
                                .r#type
                                .get()
                                .must(),
                            member_type,
                        )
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
                if binding.kind == BindingKind::Function {
                    return self.address_of_named_function(
                        expr,
                        operand,
                        scope,
                        (name, naming),
                        binding,
                        result,
                    );
                }
            }
        }
        self.address_of_expression(expr, operand, scope, qualified_name)
    }

    fn member_function_pointer_type(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<&'a Type, AnalyzerFailure> {
        Ok(crate::compat::cpp_try!(
            self.types_.member_pointer(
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
                function.base.r#type.get().must().canonical_type(),
            )
        ))
    }

    fn address_of_expression(
        &self,
        expr: Node<'a, UnaryExpr>,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        qualified_name: impl Fn() -> Option<RefNode<'a, Name>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let mut template_naming: Option<&'a ClassEntity> = None;
        let mut template_functions: Option<&'a FunctionList> = None;
        if let Some(name) = qualified_name()
            && name.get().last_component().has_arguments
        {
            let prefix = crate::compat::cpp_try!(self.name_prefix_of(name.get(), scope, false));
            if self.failed() {
                return Ok(None);
            }
            if let Some(prefix_scope) = prefix.scope.filter(|scope| scope.kind == ScopeKind::Class)
                && let Some(entity) = prefix.entity
            {
                template_naming = ClassOfRef(entity.get().r#type.get().must());
                let key = crate::compat::cpp_try!(self.name_key(name.get().last_component()));
                template_functions = crate::compat::cpp_try!(self.names_.qualified(
                    prefix_scope.get(),
                    key,
                    LookupFilter::Ordinary,
                ))
                .functions
                .map(ArenaNode::as_ref);
            }
        }
        let Some(inner) = crate::compat::cpp_try!(self.typed(Some(operand), scope)) else {
            return Ok(None);
        };
        if inner.flags() & kOverloadSet != 0 {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                None,
                ValueCategory::PRValue,
            ));
            facts.as_ref().set_flags(kOverloadSet);
            facts.set_tagged_p0(|f| &f.data, inner.functions());
            facts.set_link_graph(|f| &f.entity, inner.entity.handle());
            if template_naming.is_some() {
                crate::compat::cpp_try!(
                    self.member_address_index_
                        .set(expr.as_ptr().cast(), self.member_addresses_.len() as u32,)
                );
                crate::compat::cpp_try!(self.member_addresses_.push(MemberAddress {
                    naming: template_naming,
                    scope: Some(scope.as_ref()),
                    functions: template_functions,
                }));
            }
            return Ok(Some(facts.as_ref()));
        }
        if template_naming.is_some()
            && let Some(entity) = inner.entity.get()
            && entity.kind() == EntityKind::Function
        {
            crate::compat::cpp_try!(Self::check_function_access(
                self,
                inner.entity.get_as::<FunctionEntity>(),
                template_functions,
                template_naming,
                template_naming,
                Some(scope.as_ref()),
                expr_ref.base_.location,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        if qualified_name().is_some()
            && let Some(function) = inner.entity.get_as::<FunctionEntity>()
            && function.member.get()
            && !function.is_static.get()
        {
            let ty = crate::compat::cpp_try!(self.member_function_pointer_type(function));
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ));
            facts.set_link_graph(|f| &f.entity, inner.entity.handle());
            return Ok(Some(facts.as_ref()));
        }
        if !crate::compat::cpp_try!(self.check_resolved(operand)) {
            return Ok(None);
        }
        let overloaded = if MayOverload(operand) {
            crate::compat::cpp_try!(self.unary_operator(expr, false, scope))
        } else {
            None
        };
        if overloaded.is_some() {
            return Ok(overloaded);
        }
        if self.failed() {
            return Ok(None);
        }
        if inner.category() != ValueCategory::LValue || inner.flags() & kBitField != 0 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(if inner.category() != ValueCategory::LValue {
                    c"taking the address of an rvalue"
                } else {
                    c"taking the address of a bit-field"
                }),
                false,
            ));
            return Ok(None);
        }
        if self.c_source_.get() {
            crate::compat::cpp_try!(
                self.check_c_register_address(operand, expr_ref.base_.location)
            );
        }
        crate::compat::cpp_try!(self.odr_use_constants(operand, None));
        let ty = crate::compat::cpp_try!(self.types_.pointer(inner.r#type.get().must()));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(ty),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }

    fn address_of_named_function(
        &self,
        expr: Node<'a, UnaryExpr>,
        operand: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
        (name, naming): (RefNode<'a, Name>, Option<&'a ClassEntity>),
        binding: ArenaNode<'a, Binding>,
        result: LookupResult<'a>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let function = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        let function_ref = function.as_ref();
        let several = result
            .functions
            .is_some_and(|functions| !functions.as_ref().next.is_null())
            || function_ref.templated.get();
        if !several {
            crate::compat::cpp_try!(self.check_not_deleted(function_ref, name.location));
        }
        if !several && !crate::compat::cpp_try!(self.require_deduced(function_ref, name.location)) {
            return Ok(None);
        }
        if !several && (!function_ref.member.get() || function_ref.is_static.get()) {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                naming,
                naming,
                Some(scope.as_ref()),
                name.location,
            ));
            if self.failed() {
                return Ok(None);
            }
            let canonical_fn_ty = function_ref.base.r#type.get().must().canonical_type();
            let inner = crate::compat::cpp_try!(self.new_facts_node(
                operand,
                Some(canonical_fn_ty),
                ValueCategory::LValue,
            ));
            inner.set_link(|f| &f.entity, Some(function.upcast()));
            crate::compat::cpp_try!(self.odr_use_node(function, false, Some(expr.upcast()),));
            let ty = crate::compat::cpp_try!(self.types_.pointer(canonical_fn_ty));
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(ty),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if !several {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                naming,
                naming,
                Some(scope.as_ref()),
                name.location,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        let inner = crate::compat::cpp_try!(self.new_facts_node(
            operand,
            if several {
                None
            } else {
                Some(function_ref.base.r#type.get().must().canonical_type())
            },
            ValueCategory::LValue,
        ));
        inner.set_link(|f| &f.entity, Some(function.upcast()));
        let result_functions = result.functions.map(ArenaNode::as_ref);
        inner.set_tagged_p0(|f| &f.data, result_functions);
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            None,
            ValueCategory::PRValue,
        ));
        facts.set_link(|f| &f.entity, Some(function.upcast()));
        facts.set_tagged_p0(|f| &f.data, result_functions);
        self.last_functions_.set(result.functions);
        self.last_callee_function_.set(Some(function));
        if several {
            inner.as_ref().or_flags(kOverloadSet);
            facts.as_ref().or_flags(kOverloadSet);
            crate::compat::cpp_try!(
                self.member_address_index_
                    .set(expr.as_ptr().cast(), self.member_addresses_.len() as u32,)
            );
            crate::compat::cpp_try!(self.member_addresses_.push(MemberAddress {
                naming,
                scope: Some(scope.as_ref()),
                functions: None,
            }));
            return Ok(Some(facts.as_ref()));
        }
        let mp = crate::compat::cpp_try!(self.member_function_pointer_type(function_ref));
        facts.set_link_ref(|f| &f.r#type, Some(mp));
        crate::compat::cpp_try!(self.odr_use_node(function, false, Some(expr.upcast()),));
        self.last_functions_.set(result.functions);
        self.last_callee_function_.set(Some(function));
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(in super::super) fn unary(
        &self,
        expr: Node<'a, UnaryExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        match expr_ref.op {
            TokenKind::OP_AMP => return self.address_of(expr, scope),
            TokenKind::OP_INC | TokenKind::OP_DEC => return self.increment(expr, scope),
            _ => {}
        }
        let operand_expr = expr_ref.operand.get().must();
        let Some(operand) = crate::compat::cpp_try!(self.typed(Some(operand_expr), scope)) else {
            return Ok(None);
        };
        if expr_ref.op == TokenKind::OP_STAR && operand.flags() & kOverloadSet != 0 {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                None,
                ValueCategory::LValue,
            ));
            facts.as_ref().set_flags(kOverloadSet);
            facts.set_tagged_p0(|f| &f.data, operand.functions());
            facts.set_link_graph(|f| &f.entity, operand.entity.handle());
            return Ok(Some(facts.as_ref()));
        }
        if !crate::compat::cpp_try!(self.check_resolved(operand_expr)) {
            return Ok(None);
        }
        let overloaded = if MayOverload(operand_expr) {
            crate::compat::cpp_try!(self.unary_operator(expr, false, scope))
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
        let ty = crate::compat::cpp_try!(self.decayed(operand));
        match expr_ref.op {
            TokenKind::OP_STAR => {
                if !IsPointer(ty) || (IsVoid(ty.element_type().must()) && !self.c_source_.get()) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr_ref.base_.location,
                        Message::new(
                            c"indirection requires a pointer to an object or function type"
                        ),
                        false,
                    ));
                    return Ok(None);
                }
                crate::compat::cpp_try!(self.convert_operand(operand_expr, ty));
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        ty.element_type(),
                        ValueCategory::LValue,
                    ))
                    .as_ref(),
                ));
            }
            TokenKind::OP_LNOT => {
                crate::compat::cpp_try!(self.convert_to_bool(operand_expr));
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        self.types_.fundamental_ref(if self.c_source_.get() {
                            FundamentalType::Int
                        } else {
                            FundamentalType::Bool
                        }),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ));
            }
            TokenKind::OP_PLUS | TokenKind::OP_MINUS => {
                if expr_ref.op == TokenKind::OP_PLUS && IsPointer(ty) {
                    crate::compat::cpp_try!(self.convert_operand(operand_expr, ty));
                    return Ok(Some(
                        crate::compat::cpp_try!(self.new_facts_node(
                            expr.upcast(),
                            Some(ty),
                            ValueCategory::PRValue,
                        ))
                        .as_ref(),
                    ));
                }
                if !IsArithmetic(ty)
                    && !IsIntegralOrUnscopedEnum(ty)
                    && !IsComplex(ty)
                    && !(ty.unqualified_type().kind == TypeKind::Vector
                        && ty.unqualified_type().owner.is_null())
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr_ref.base_.location,
                        Message::new(c"unary + or - requires an arithmetic operand"),
                        false,
                    ));
                    return Ok(None);
                }
            }
            TokenKind::OP_COMPL => {
                if !IsIntegralOrUnscopedEnum(ty)
                    && !IsComplex(ty)
                    && !(ty.unqualified_type().kind == TypeKind::Vector
                        && ty.unqualified_type().owner.is_null()
                        && IsIntegralType(ty.unqualified_type().element_type().must()))
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr_ref.base_.location,
                        Message::new(c"~ requires an integral operand"),
                        false,
                    ));
                    return Ok(None);
                }
            }
            _ => {
                return Err(Self::error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"unsupported unary operator"),
                ));
            }
        }
        let result = if IsComplex(ty) || ty.unqualified_type().kind == TypeKind::Vector {
            ty.unqualified_type()
        } else {
            self.promoted(self.field_promoted(operand, ty))
        };
        crate::compat::cpp_try!(self.convert_operand(operand_expr, result));
        Ok(Some(
            crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(result),
                ValueCategory::PRValue,
            ))
            .as_ref(),
        ))
    }
}
#[cold]
#[inline(never)]
pub(super) fn missing_scope() -> ! {
    panic!("expression scope")
}
#[inline(always)]
pub(super) fn req_scope<'a>(scope: Option<ArenaNode<'a, Scope>>) -> ArenaNode<'a, Scope> {
    scope.unwrap_or_else(|| missing_scope())
}
impl<'a> Analyzer<'a> {
    pub(in super::super) fn typed(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(None);
        };
        let uses = self.names_.dependent_uses();
        let values = self.names_.value_parameter_uses();
        let facts = if expr.explicit_c_extension.get() {
            crate::compat::cpp_try!(self.typed_c_extension(expr, scope))
        } else {
            crate::compat::cpp_try!(self.typed_form(expr, Some(scope)))
        };
        match expr.kind {
            ExprKind::Sizeof | ExprKind::TypeTrait | ExprKind::Requires | ExprKind::Concept => {
                let next = values.wrapping_add(u64::from(self.names_.dependent_uses() != uses));
                self.names_.set_value_parameter_uses(next);
                self.names_.set_dependent_uses(uses);
            }
            ExprKind::SizeofPack => {
                self.names_.set_value_parameter_uses(values.wrapping_add(1));
                self.names_.set_dependent_uses(uses);
            }
            ExprKind::Delete | ExprKind::Throw => {
                self.names_.set_dependent_uses(uses);
                self.names_.set_value_parameter_uses(values);
            }
            ExprKind::BuiltinTrait => {
                let r#trait = expr.cast::<BuiltinTraitExpr>().r#trait;
                if r#trait < GnuTrait::UnderlyingType || r#trait == GnuTrait::ClassifyType {
                    let next = values.wrapping_add(u64::from(self.names_.dependent_uses() != uses));
                    self.names_.set_value_parameter_uses(next);
                    self.names_.set_dependent_uses(uses);
                }
            }
            _ => {}
        }
        if let Some(facts_ref) = facts {
            if self.names_.dependent_uses() != uses {
                facts_ref.or_flags(kDependentUse);
                self.names_.note_value_parameter_use();
            }
            if self.names_.value_parameter_uses() != values {
                facts_ref.or_flags(kValueDependentUse);
            }
        }
        Ok(facts)
    }
    #[inline(never)]
    pub(in super::super) fn typed_form(
        &self,
        expr: Node<'a, Expr>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, expr.location));
        self.expression_scope_.set(scope);
        let pretyped = self.pretyped_.get();
        if pretyped[0].is_some_and(|p| ptr::eq(p.as_ptr(), expr.as_ptr()))
            || pretyped[1].is_some_and(|p| ptr::eq(p.as_ptr(), expr.as_ptr()))
            || expr
                .get()
                .facts
                .get()
                .is_some_and(|f| f.flags() & kImplicit != 0)
        {
            return Ok(Some(self.typed_already(expr)));
        }
        match expr.kind {
            ExprKind::Id => self.id_expression(expr.cast::<IdExpr>(), req_scope(scope)),
            ExprKind::Concept => self.concept_reference(expr.cast::<IdExpr>(), req_scope(scope)),
            ExprKind::LabelAddress => {
                let Some(function) = self.body_field(|body| &body.function).flatten() else {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"label address requires a function body"),
                    ));
                };
                let label = expr.cast::<LabelAddressExpr>();
                self.arena_
                    .set_ast_link(label, |l| &l.function, Some(function));
                // A label address requires a definition but does not jump.
                crate::compat::cpp_try!(self.gotos_.push(
                    super::super::analysis_records_h::PendingGoto {
                        label: label.get().label.get().must(),
                        location: expr.location,
                        scope: None,
                        initialized: 0,
                    },
                ));
                let void = self.types_.fundamental_ref(FundamentalType::Void).must();
                let ty = crate::compat::cpp_try!(self.types_.pointer(void));
                Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr,
                        Some(ty),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ))
            }
            ExprKind::Requires => {
                self.requires_expression(expr.cast::<RequiresExpr>(), req_scope(scope))
            }
            ExprKind::Literal => self.literal(expr.cast::<LiteralExpr>()),
            ExprKind::KeywordLiteral => {
                self.keyword_literal(expr.cast::<KeywordLiteralExpr>(), scope)
            }
            ExprKind::Selection => {
                c_selection::run(self, expr.cast::<SelectionExpr>(), req_scope(scope))
            }
            ExprKind::Paren => {
                let inner = crate::compat::cpp_try!(self.typed(
                    Some(expr.cast::<ParenExpr>().get().inner.get()),
                    req_scope(scope),
                ));
                self.arena_.set_ast_link(expr, |e| &e.facts, inner);
                Ok(inner)
            }
            ExprKind::Binary => self.binary_chain(expr.cast::<BinaryExpr>(), req_scope(scope)),
            ExprKind::Assign => self.assignment(expr.cast::<BinaryExpr>(), req_scope(scope)),
            ExprKind::Conditional => {
                let choice = expr.cast::<ConditionalExpr>();
                let facts = crate::compat::cpp_try!(self.conditional(choice, scope));
                if let Some(facts) = facts {
                    let choice_ref = choice.get();
                    facts.set_value(u64::from(
                        self.folding_condition(choice_ref.condition.get().must()),
                    ));
                    if facts.category() != ValueCategory::PRValue {
                        let then_expr = choice_ref
                            .then_expr
                            .get()
                            .unwrap_or_else(|| choice_ref.condition.get().must());
                        let else_expr = choice_ref.else_expr.get().must();
                        facts.set_potential_result(
                            then_expr.get().facts.get().must().potential_result()
                                || else_expr.get().facts.get().must().potential_result(),
                        );
                    }
                }
                Ok(facts)
            }
            ExprKind::Unary => self.unary(expr.cast::<UnaryExpr>(), req_scope(scope)),
            ExprKind::Postfix => self.increment(expr.cast::<UnaryExpr>(), req_scope(scope)),
            ExprKind::Call => {
                let call = expr.cast::<CallExpr>();
                let result = crate::compat::cpp_try!(self.call(call, req_scope(scope), None));
                if self.c_source_.get()
                    && let Some(facts) = result
                    && let Some(ty) = facts.r#type.get()
                    && ty.kind == TypeKind::Enum
                    && ty
                        .entity
                        .get_as::<EnumEntity>()
                        .is_some_and(|e| e.underlying.is_null())
                {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"a call has incomplete enumeration return type"),
                    ));
                }
                Ok(result)
            }
            ExprKind::FunctionalCast => {
                self.functional_cast(expr.cast::<FunctionalCastExpr>(), req_scope(scope))
            }
            ExprKind::Subscript => self.subscript(expr.cast::<SubscriptExpr>(), req_scope(scope)),
            ExprKind::Member => {
                self.member_access_expression(expr.cast::<MemberExpr>(), req_scope(scope))
            }
            ExprKind::Cast => self.cast_expression(expr.cast::<CastExpr>(), req_scope(scope)),
            ExprKind::Sizeof => self
                .size_of(expr.cast::<SizeofExpr>(), req_scope(scope))
                .map(|f| f.map(ArenaNode::as_ref)),
            ExprKind::SizeofPack => {
                let mut count = 0;
                if !crate::compat::cpp_try!(self.pack_size(
                    expr.cast::<SizeofPackExpr>().get().pack.get().must(),
                    req_scope(scope).as_ref(),
                    &mut count,
                )) {
                    return Err(Self::error(
                        self,
                        expr.location,
                        Message::new(c"sizeof... of a name that is no parameter pack"),
                    ));
                }
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    expr,
                    Some(self.types_.size_type_ref()),
                    ValueCategory::PRValue,
                ));
                facts.as_ref().set_value(count);
                Ok(Some(facts.as_ref()))
            }
            ExprKind::Lambda => {
                self.names_.note_dependent_use();
                self.lambda_expression(expr.cast::<LambdaExpr>(), req_scope(scope))
            }
            ExprKind::New => self.allocation(expr.cast::<NewExpr>(), scope),
            ExprKind::Delete => self.deletion(expr.cast::<DeleteExpr>(), scope),
            ExprKind::BracedInit => Err(Self::error(
                self,
                expr.location,
                Message::new(c"a braced-init-list is not an expression here"),
            )),
            ExprKind::Coroutine => self.coroutine_operation(expr.cast::<CoroutineExpr>(), scope),
            ExprKind::Throw => self.throw_expression(expr.cast::<ThrowExpr>(), scope),
            ExprKind::Statement => self.statement_expression(expr.cast::<StatementExpr>(), scope),
            ExprKind::BuiltinTrait => {
                self.builtin_trait(Some(expr.cast::<BuiltinTraitExpr>()), req_scope(scope))
            }
            ExprKind::TypeTrait => {
                let tr = expr.cast::<TypeTraitExpr>();
                if tr.keyword == TokenKind::KW_ALIGNOF {
                    return Ok(self
                        .alignof_expression(tr, req_scope(scope))?
                        .map(ArenaNode::as_ref));
                }
                if tr.keyword == TokenKind::KW_NOEXCEPT && !tr.get().operand.is_null() {
                    return self.noexcept_expression(tr, req_scope(scope));
                }
                if tr.keyword == TokenKind::KW_TYPEID {
                    return self.typeid_expression(tr, req_scope(scope));
                }
                Err(Self::error(
                    self,
                    expr.location,
                    Message::new(c"unsupported type trait"),
                ))
            }
            ExprKind::Fold => Err(Self::error(
                self,
                expr.location,
                Message::new(c"a fold-expression without a pack to expand"),
            )),
            _ => Err(Self::error(
                self,
                expr.location,
                Message::new(c"unsupported expression"),
            )),
        }
    }
}
