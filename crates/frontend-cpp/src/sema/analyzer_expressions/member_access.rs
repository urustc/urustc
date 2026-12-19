use super::*;
impl<'a> Analyzer<'a> {
    pub(in super::super) fn id_expression(
        &self,
        expr: Node<'a, IdExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let name = expr_ref.name.get().must();
        let last = name.get().last_component();
        let operator_id = last.kind == NameComponentKind::Operator
            || last.kind == NameComponentKind::LiteralOperator;
        if (last.kind == NameComponentKind::Identifier || operator_id) && last.has_arguments {
            let mut prefix = NamePrefix::empty();

            let result = if operator_id {
                crate::compat::cpp_try!(self.operator_function_lookup(name.get(), scope))
            } else if !name.qualified() {
                crate::compat::cpp_try!(self.unqualified(
                    scope,
                    last.identifier().must(),
                    LookupFilter::Ordinary,
                ))
            } else {
                prefix = crate::compat::cpp_try!(self.name_prefix_of(name.get(), scope, false));
                crate::compat::cpp_try!(self.lookup_in(
                    &prefix,
                    last.identifier().must(),
                    LookupFilter::Ordinary,
                ))
            };
            if self.failed() {
                return Ok(None);
            }
            if let Some(binding_ref) = result.binding
                && Self::variable_template_of(Some(binding_ref.as_ref())).is_some()
            {
                if self.semantic()
                    && self.template_depth_.get() == 0
                    && let Some(ps) = prefix.scope
                    && ps.kind == ScopeKind::Class
                {
                    crate::compat::cpp_try!(Self::check_access(
                        self,
                        Some(binding_ref.as_ref()),
                        ps.get().entity.get_as::<ClassEntity>(),
                        None,
                        Some(scope.as_ref()),
                        name.location,
                    ));
                }
                let specialization = crate::compat::cpp_try!(self.variable_template_binding(
                    binding_ref,
                    last,
                    scope,
                ));
                if self.failed() {
                    return Ok(None);
                }
                return self.binding_expression(
                    expr.upcast(),
                    Some(name),
                    LookupResult {
                        binding: specialization,
                        functions: None,
                        ambiguous: false,
                        injected_template: false,
                        shared: false,
                        redeclared: false,
                        virtual_base: 0,
                    },
                    Some(scope),
                );
            }
            if result
                .binding
                .is_none_or(|binding| binding.kind != BindingKind::Function)
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    name.location,
                    Message::new(c"template-id does not name a function template"),
                    false,
                ));
                return Ok(None);
            }
            let Some(set) = crate::compat::cpp_try!(self.explicit_specializations(
                last,
                result.functions,
                scope,
            )) else {
                return Ok(None);
            };
            let first_binding = set.get_same_link(|n| &n.binding).must();
            let first_entity = first_binding.get_same_link(|b| &b.entity).must();
            let first_function = first_entity.cast::<FunctionEntity>();
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                None,
                ValueCategory::LValue,
            ));
            facts.set_link(|f| &f.entity, Some(first_entity));
            facts.set_tagged_p0(|f| &f.data, Some(set.as_ref()));
            self.last_functions_.set(Some(set));
            self.last_callee_function_.set(Some(first_function));
            if !set.next.is_null()
                || first_function.templated.get()
                || first_binding.r#type.get().must().kind == TypeKind::Pack
            {
                facts.as_ref().or_flags(kOverloadSet);
            } else {
                if !self.callee_name_.get()
                    && !crate::compat::cpp_try!(
                        self.require_deduced(first_function.as_ref(), expr_ref.base_.location)
                    )
                {
                    return Ok(None);
                }
                facts.set_link_ref(|f| &f.r#type, first_entity.as_ref().r#type.get());
                crate::compat::cpp_try!(
                    self.check_not_deleted(first_function.as_ref(), expr_ref.base_.location)
                );
                crate::compat::cpp_try!(self.odr_use_node(
                    first_function,
                    false,
                    Some(expr.upcast()),
                ));
                self.last_functions_.set(Some(set));
                self.last_callee_function_.set(Some(first_function));
            }
            let canonical = facts.as_ref().r#type.get().map(Type::canonical_type);
            facts.set_link_ref(|f| &f.r#type, canonical);
            return Ok(Some(facts.as_ref()));
        }
        if last.kind == NameComponentKind::Conversion && !last.has_arguments {
            return self.conversion_name(expr, scope);
        }
        let operator_name = operator_id && !last.has_arguments;
        if last.kind != NameComponentKind::Identifier && !operator_name {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"template and special member names are not supported here"),
            ));
        }
        let result;
        if operator_name {
            result = crate::compat::cpp_try!(self.operator_function_lookup(name.get(), scope));
            if self.failed() {
                return Ok(None);
            }
            if !result.found() && name.qualified() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    name.location,
                    Message::new(c"undeclared name"),
                    false,
                ));
                return Ok(None);
            }
            if !result.found() {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"undeclared name"),
                ));
            }
            if result.ambiguous {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"ambiguous name"),
                ));
            }
        } else if !name.qualified() {
            result = crate::compat::cpp_try!(self.unqualified(
                scope,
                last.identifier().must(),
                LookupFilter::Ordinary,
            ));
            if !result.found() {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"undeclared name"),
                ));
            }
            if result.ambiguous {
                return Err(Self::error(
                    self,
                    name.location,
                    Message::new(c"ambiguous name"),
                ));
            }
        } else {
            result = crate::compat::cpp_try!(self.lookup_name(
                name.get(),
                scope,
                LookupFilter::Ordinary,
            ));
        }
        if self.failed() {
            return Ok(None);
        }
        if Self::variable_template_of(result.binding.map(ArenaNode::as_ref)).is_some() {
            Self::substitution_error(
                self,
                name.location,
                Message::new(c"a variable template named without template arguments"),
                false,
            )?;
            return Ok(None);
        }
        self.binding_expression(expr.upcast(), Some(name), result, Some(scope))
    }
    #[inline(never)]
    pub(in super::super) fn conversion_name(
        &self,
        expr: Node<'a, IdExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let name = expr.get().name.get().must();
        self.last_prefix_.set(NamePrefix::empty());
        let mut home;
        if name.qualified() {
            self.last_prefix_
                .set(crate::compat::cpp_try!(self.name_prefix_of(
                    name.get(),
                    scope,
                    false
                )));
            if self.failed() {
                return Ok(None);
            }
            home = self.last_prefix_.get().scope.map(GraphRef::get);
        } else {
            home = Some(scope.as_ref());
            while let Some(current) = home
                && current.kind != ScopeKind::Class
            {
                home = current.parent.get();
            }
        }
        let Some(cls) = home
            .filter(|h| h.kind == ScopeKind::Class)
            .and_then(|h| h.entity.get_as::<ClassEntity>())
        else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"a conversion-function-id that names no class member"),
                false,
            ));
            return Ok(None);
        };
        if !cls.templ.is_null() || !cls.complete.get() {
            crate::compat::cpp_try!(self.require_complete(Some(cls)));
        }
        let target = if self.failed() {
            None
        } else {
            crate::compat::cpp_try!(
                self.type_id(name.get().last_component().conversion().must().get(), scope,)
            )
        };
        let functions = if let Some(target) = target {
            crate::compat::cpp_try!(self.conversion_lookup(
                cls,
                target.canonical_type(),
                name.location,
            ))
        } else {
            None
        };
        let Some(functions) = functions else {
            return Ok(None);
        };
        self.binding_expression(
            expr.upcast(),
            Some(name),
            LookupResult {
                binding: functions.get_same_link(|f| &f.binding),
                functions: Some(functions),
                ambiguous: false,
                injected_template: false,
                shared: false,
                redeclared: false,
                virtual_base: 0,
            },
            Some(scope),
        )
    }
    pub(in super::super) fn cast_expression(
        &self,
        expr: Node<'a, CastExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let mut runtime_type = None;
        let expr_ref = expr.get();
        let target = self.type_id_for_use(
            expr_ref.r#type.get().must().get(),
            scope,
            false,
            self.c_source_.get().then_some(&mut runtime_type),
            super::super::analyzer_h::DeclaratorUse::TypeId,
        )?;
        if let Some(target) = target
            && expr_ref.cast == TokenKind::KW_DYNAMIC_CAST
            && self.semantic()
        {
            return self.dynamic_cast_expression(expr, target, scope);
        }
        if self.c_source_.get()
            && let Some(target) = target
            && self.semantic()
            && let Some(record) = ClassOfRef(target)
            && record.key.get() == TokenKind::KW_UNION
        {
            return Ok(self
                .c_union_cast(expr, target, record, scope)?
                .map(ArenaNode::as_ref));
        }
        let facts = if target.is_some() {
            crate::compat::cpp_try!(self.explicit_conversion(
                expr.upcast(),
                target,
                expr_ref.operand.get(),
                expr_ref.cast,
                Some(scope),
            ))
        } else {
            None
        };
        let Some(facts) = facts else {
            return Ok(None);
        };
        let target = target.must();
        if let Some(bounds) = runtime_type {
            self.graph_
                .set_runtime_bounds(expr.as_ptr().cast(), bounds.as_ref())?;
            facts.or_flags(super::super::expression_facts_h::kRuntimeTypeEvaluation);
        }
        if self.c_source_.get()
            && target.unqualified_type().kind == TypeKind::Pointer
            && target.unqualified_type().element_type().is_some_and(|e| {
                self.types_
                    .fundamental_ref(FundamentalType::Void)
                    .is_some_and(|v| ptr::eq(e, v))
            })
        {
            let operand = expr_ref.operand.get().must();
            if IsIntegralOrUnscopedEnum(operand.get().facts.get().must().r#type.get().must())
                && self.note_c_null_constant(operand)?
            {
                facts.or_flags(super::super::expression_facts_h::kNullLiteral);
            }
        }
        if expr_ref.cast == TokenKind::KW_DYNAMIC_CAST && self.semantic() {
            let from = expr_ref
                .operand
                .get()
                .must()
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must();
            let mut source: Option<&'a ClassEntity> = None;
            let mut goal: Option<&'a ClassEntity> = None;
            if target.kind == TypeKind::Pointer {
                let pointer = if from.kind == TypeKind::Array {
                    None
                } else {
                    Some(from.unqualified_type())
                };
                source = pointer
                    .filter(|p| p.kind == TypeKind::Pointer)
                    .and_then(|p| ClassOfRef(p.element_type().must()));
                goal = ClassOfRef(target.element_type().must());
            } else if target.is_reference() {
                source = ClassOfRef(from);
                goal = ClassOfRef(target.element_type().must());
            }
            if source.is_none()
                || goal.is_none()
                || (!ptr::eq(source.unwrap(), goal.unwrap())
                    && !crate::compat::cpp_try!(self.conversions().is_base_of(goal, source)))
            {
                if source.is_none_or(|s| !s.polymorphic.get()) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr_ref.base_.location,
                        Message::new(c"a dynamic_cast of an operand of no polymorphic class"),
                        false,
                    ));
                    return Ok(None);
                }
                return Err(Self::error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"a dynamic_cast needing a run-time check is not supported here"),
                ));
            }
        }
        Ok(Some(facts))
    }
    // A placeholder cast deduces one value type independently of any
    // enclosing declaration that also happens to use auto.
    fn auto_cast_type(
        &self,
        expr: &'a FunctionalCastExpr,
        specifiers: &Specifiers<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let arguments = if let Some(list) = expr.braced.get() {
            list.get().elements.as_nodes()
        } else {
            expr.arguments.as_nodes()
        };
        let [Some(operand)] = arguments else {
            return Err(self.error(
                expr.base_.location,
                Message::new(c"auto cast requires one expression"),
            ));
        };
        if operand.is::<BracedInitList>() {
            return Err(self.error(
                expr.base_.location,
                Message::new(c"auto cast requires an expression"),
            ));
        }
        let saved = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        let result = self.deduced_type(
            specifiers,
            self.auto_placeholder_ref().must(),
            None,
            Some(Some(*operand)),
            scope,
            expr.base_.location,
            false,
        );
        self.auto_deduced_.set(saved);
        result
    }

    #[inline(never)]
    pub(in super::super) fn functional_cast(
        &self,
        expr: Node<'a, FunctionalCastExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        if !expr_ref.compound_type.is_null() {
            return Ok(self.c_compound_literal(expr, scope)?.map(ArenaNode::as_ref));
        }
        let deduction = if self.cxx17_.get() {
            self.deduction_template(expr_ref.r#type.as_slice(), scope)?
        } else {
            None
        };
        if let Some(deduction) = deduction
            && deduction.kind == TypeKind::TemplateTemplateParameter
        {
            let target = self.dependent_decltype(expr.upcast(), scope)?;
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    target,
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        let target = if let Some(deduction) = deduction {
            let arguments = if let Some(braced) = expr_ref.braced.get() {
                braced.get().elements.as_nodes()
            } else {
                expr_ref.arguments.as_nodes()
            };
            self.deduce_class_type(
                deduction.entity.get_as::<ClassEntity>().must(),
                arguments,
                scope,
                expr_ref.base_.location,
                false,
                expr_ref.braced.get(),
            )?
        } else {
            let mut specifiers = Specifiers::zeroed();
            self.specifiers(expr_ref.r#type.view(), scope, &mut specifiers, false, false)?;
            if self.cxx_edition_.get() >= 23
                && specifiers
                    .r#type
                    .is_some_and(|t| ptr::from_ref(t) == self.auto_placeholder())
                && !self.failed()
            {
                self.auto_cast_type(expr_ref, &specifiers, scope)?
            } else {
                specifiers.r#type
            }
        };
        if self.failed() {
            return Ok(None);
        }
        let Some(target) =
            target.filter(|&t| self.auto_placeholder_.get().is_none_or(|p| !ptr::eq(t, p)))
        else {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(c"functional cast without a type"),
            ));
        };
        if let Some(braced) = expr_ref.braced.get()
            && target.is_reference()
        {
            let location = expr_ref.base_.location;
            crate::compat::cpp_try!(self.list_argument(braced, target, scope, location));
            if self.failed() {
                return Ok(None);
            }
            let list = braced.upcast().get().facts.get().must();
            if !list.r#type.get().must().is_reference()
                && crate::compat::cpp_try!(
                    self.convert_node(braced.upcast(), target, false, false,)
                )
                .is_none()
            {
                return Ok(None);
            }
            let mut category = ValueCategory::PRValue;
            let result = Self::result_category(target, &mut category);
            let facts =
                crate::compat::cpp_try!(self.new_facts_node(expr.upcast(), Some(result), category));
            facts
                .as_ref()
                .or_flags(super::super::expression_facts_h::kReferenceCast);
            facts.set_tagged_p2(|f| &f.data, Some(target));
            crate::compat::cpp_try!(self.check_temporary_destruction(Some(list), location));
            return Ok(Some(facts.as_ref()));
        }
        if target.unqualified_type().kind == TypeKind::Class {
            let mut view = DraftVal::<'a, Initializer>::zeroed();
            view.set(
                |i| &i.kind,
                if !expr_ref.braced.is_null() {
                    InitializerKind::Braced
                } else {
                    InitializerKind::Parenthesized
                },
            );
            view.set_child(|i| &i.expression, expr_ref.braced.get().map(Node::upcast));
            view.set_opt_child_list(
                |i| &i.arguments,
                ArenaSlice::from_slice(expr_ref.arguments.as_slice()),
            );
            view.set(|i| &i.location, expr_ref.base_.location);
            return self.class_prvalue(expr.upcast(), target, view.as_view(), Some(scope));
        }
        if let Some(braced) = expr_ref.braced.get()
            && (target.unqualified_type().kind == TypeKind::Vector
                || PartList(target, Some(braced)))
        {
            crate::compat::cpp_try!(self.list_initialize(braced, target, scope, false));
            return if self.failed() {
                Ok(None)
            } else {
                Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(target.unqualified_type()),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ))
            };
        }
        if let Some(braced) = expr_ref.braced.get()
            && target.kind == TypeKind::Array
        {
            if !target.has_array_bound() && braced.get().elements.is_empty() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"empty initializer for an array of unknown bound"),
                    false,
                ));
                return Ok(None);
            }
            let list = crate::compat::cpp_try!(self.braced_list(braced, Some(target), scope));
            if self.failed() {
                return Ok(None);
            }
            // The list is read only after the failure test: a substitution
            // failure in the list leaves it null (C++ tests failed() first).
            let list = list.must();
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                list.r#type.get(),
                ValueCategory::PRValue,
            ));
            crate::compat::cpp_try!(
                self.check_temporary_destruction(Some(facts.as_ref()), expr_ref.base_.location)
            );
            return Ok(Some(facts.as_ref()));
        }
        if let Some(braced) = expr_ref.braced.get() {
            if crate::compat::cpp_try!(self.direct_enum_list(braced, target, scope)) {
                return if self.failed() {
                    Ok(None)
                } else {
                    Ok(Some(
                        crate::compat::cpp_try!(self.new_facts_node(
                            expr.upcast(),
                            Some(target.unqualified_type()),
                            ValueCategory::PRValue,
                        ))
                        .as_ref(),
                    ))
                };
            }
            if braced.get().elements.len() > 1 {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"list-initialization of a scalar from several values"),
                    false,
                ));
                return Ok(None);
            }
            if braced.get().elements.len() == 1 {
                let element = braced.get().elements.as_slice()[0].get().must();
                if crate::compat::cpp_try!(self.typed_value(Some(element), scope)).is_none() {
                    return Ok(None);
                }
                let conversion =
                    crate::compat::cpp_try!(self.convert_node(element, target, true, false));
                if conversion.is_none()
                    || !crate::compat::cpp_try!(
                        self.check_narrowing(element, conversion, target, scope,)
                    )
                {
                    return Ok(None);
                }
                return Ok(Some(
                    crate::compat::cpp_try!(self.new_facts_node(
                        expr.upcast(),
                        Some(target.unqualified_type()),
                        ValueCategory::PRValue,
                    ))
                    .as_ref(),
                ));
            }
        } else if expr_ref.arguments.len() == 1 {
            return self.explicit_conversion(
                expr.upcast(),
                Some(target),
                expr_ref.arguments.as_slice()[0].get(),
                TokenKind::OP_LPAREN,
                Some(scope),
            );
        } else if expr_ref.arguments.len() > 1 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"functional cast of a non-class type from several values"),
                false,
            ));
            return Ok(None);
        }
        self.functional_cast_arguments(expr, expr_ref, target)
    }

    fn functional_cast_arguments(
        &self,
        expr: Node<'a, FunctionalCastExpr>,
        expr_ref: &'a FunctionalCastExpr,
        target: &'a Type,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        if target.unqualified_type().kind == TypeKind::Class {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(target.unqualified_type()),
                ValueCategory::PRValue,
            ));
            let Some(constructor) = crate::compat::cpp_try!(
                self.implicit_constructor(target.unqualified_type().class_entity().must())
            ) else {
                return Err(Self::error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"no default constructor for the class"),
                ));
            };
            crate::compat::cpp_try!(
                self.check_not_deleted(constructor.as_ref(), expr_ref.base_.location)
            );
            facts.set_link(|f| &f.entity, Some(constructor.upcast()));
            crate::compat::cpp_try!(self.odr_use_node(constructor, true, None));
            return Ok(Some(facts.as_ref()));
        }
        if IsVoid(target) {
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(target.unqualified_type()),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if IsComplex(target) || target.unqualified_type().kind == TypeKind::Vector {
            return Ok(Some(
                crate::compat::cpp_try!(self.new_facts_node(
                    expr.upcast(),
                    Some(target.unqualified_type()),
                    ValueCategory::PRValue,
                ))
                .as_ref(),
            ));
        }
        if !IsScalar(target) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"value-initialization of this type is not supported"),
                false,
            ));
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(target.unqualified_type()),
            ValueCategory::PRValue,
        ));
        facts.as_ref().or_flags(kFolded);
        facts.as_ref().set_value(0);
        Ok(Some(facts.as_ref()))
    }

    #[inline(never)]
    pub(in super::super) fn size_of(
        &self,
        expr: Node<'a, SizeofExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ExprFacts>>, AnalyzerFailure> {
        let expr_ref = expr.get();
        // The operand's kind is tested exactly, as the C++ does: a concept-id
        // (kind Concept) shares IdExpr's record and is an expression operand.
        let named = if expr_ref.r#type.is_null()
            && expr_ref.parenthesized
            && expr_ref.operand.get().must().kind == ExprKind::Id
        {
            expr_ref
                .operand
                .get()
                .must()
                .downcast::<IdExpr>()
                .and_then(|id| id.get().name.get())
        } else {
            None
        };
        let mut runtime_bounds = None;
        let mut ty = if let Some(written) = expr_ref.r#type.get() {
            self.type_id_for_use(
                written.get(),
                scope,
                false,
                Some(&mut runtime_bounds),
                super::super::analyzer_h::DeclaratorUse::TypeId,
            )?
        } else {
            None
        };
        if self.failed() {
            return Ok(None);
        }
        if let Some(named) = named
            && named.get().last_component().kind == NameComponentKind::Identifier
        {
            let found = crate::compat::cpp_try!(self.lookup_name(
                named.get(),
                scope,
                LookupFilter::Ordinary,
            ));
            if self.failed() {
                return Ok(None);
            }
            if let Some(binding) = found.binding
                && (binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias)
            {
                ty = crate::compat::cpp_try!(self.binding_type(binding.as_ref(), named.location));
            }
        }
        if ty.is_none()
            && expr_ref.parenthesized
            && crate::compat::cpp_try!(
                self.empty_functional_cast(expr_ref.operand.get().must(), scope)
            )
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"sizeof of a function type"),
                false,
            ));
            return Ok(None);
        }
        let expression_operand = ty.is_none();
        if expression_operand {
            let operand_expr = expr_ref.operand.get().must();
            let operand = if self.c_source_.get() {
                self.runtime_type_operand(Some(operand_expr), scope, false)?
            } else {
                self.unevaluated_
                    .set(self.unevaluated_.get().wrapping_add(1));
                let operand = crate::compat::cpp_try!(self.typed(Some(operand_expr), scope));
                self.unevaluated_
                    .set(self.unevaluated_.get().wrapping_sub(1));
                operand
            };
            let Some(mut operand_facts) = operand else {
                return Ok(None);
            };
            if crate::compat::cpp_try!(self.resolve_lone_function(operand_expr)) {
                operand_facts = operand_expr.get().facts.get().must();
            }
            if operand_facts.flags() & (kOverloadSet | kBoundMember) != 0
                || (!self.c_source_.get()
                    && operand_facts.r#type.get().must().kind == TypeKind::Function)
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"sizeof of a function"),
                    false,
                ));
                return Ok(None);
            }
            if operand_facts.flags() & kBitField != 0
                && (!self.c_source_.get() || operand_facts.category() != ValueCategory::PRValue)
            {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"sizeof of a bit-field"),
                    false,
                ));
                return Ok(None);
            }
            if WithoutParentheses(Some(operand_expr))
                .is_some_and(|node| node.kind != ExprKind::BuiltinTrait)
            {
                crate::compat::cpp_try!(
                    self.check_temporary_destruction(Some(operand_facts), expr_ref.base_.location)
                );
            }
            ty = operand_facts.r#type.get();
        }
        let mut ty = ty.must();
        if ty.is_reference() {
            ty = ty.element_type().must();
        }
        let mut size = 0;
        let mut alignment = 0;
        if ty.runtime_array() {
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                expr.upcast(),
                Some(self.types_.size_type_ref()),
                ValueCategory::PRValue,
            ));
            facts
                .as_ref()
                .or_flags(super::super::expression_facts_h::kRuntimeSize);
            if expression_operand {
                facts
                    .as_ref()
                    .or_flags(super::super::expression_facts_h::kRuntimeSizeOperand);
            }
            if let Some(bounds) = runtime_bounds {
                self.graph_
                    .set_runtime_bounds(expr.as_ptr().cast(), bounds.as_ref())?;
            }
            facts.set_tagged_p2(|f| &f.data, Some(ty));
            return Ok(Some(facts));
        }
        if self.c_source_.get() && (IsVoid(ty) || ty.kind == TypeKind::Function) {
            let message = c"sizeof of void or a function type is a GNU C extension";
            if !self.c_explicit_extension_.get()
                && let Some(positions) = self.positions_.get()
                && !positions.allow_gnu_c_extension(expr_ref.base_.location, message)?
            {
                Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(message),
                    false,
                )?;
                return Ok(None);
            }
            size = 1;
        } else if ty.kind == TypeKind::Function
            || IsVoid(ty)
            || (ty.kind == TypeKind::Array
                && !ty.has_array_bound()
                && ty.owner.is_null()
                && self.template_depth_.get() == 0)
            || !crate::compat::cpp_try!(self.type_size(
                ty,
                &mut size,
                &mut alignment,
                expr_ref.base_.location,
            ))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"sizeof of an incomplete or function type"),
                ClassOfRef(ty).is_some(),
            ));
            return Ok(None);
        }
        let facts = crate::compat::cpp_try!(self.new_facts_node(
            expr.upcast(),
            Some(self.types_.size_type_ref()),
            ValueCategory::PRValue,
        ));
        facts.as_ref().set_value(size);
        if SpecializationType(ty) {
            facts.as_ref().or_flags(kSpecializationQuery);
        }
        Ok(Some(facts))
    }
    pub(in super::super) fn empty_functional_cast(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(cast) = expr.downcast::<FunctionalCastExpr>() {
            let cast_ref = cast.get();
            return Ok(cast_ref.arguments.is_empty() && cast_ref.braced.is_null());
        }
        let Some(call) = expr.downcast::<CallExpr>() else {
            return Ok(false);
        };
        if !call.get().arguments.is_empty() {
            return Ok(false);
        }
        // Kind Id exactly, as the C++ tests (a concept-id shares the record).
        let Some(callee) = call
            .get()
            .callee
            .node()
            .filter(|c| c.kind == ExprKind::Id)
            .and_then(|c| c.downcast::<IdExpr>())
        else {
            return Ok(false);
        };
        let name = callee.get().name.get().must();
        let last = name.get().last_component();
        if last.kind != NameComponentKind::Identifier {
            return Ok(false);
        }
        let found = if name.qualified() {
            crate::compat::cpp_try!(self.lookup_name(name.get(), scope, LookupFilter::Ordinary))
        } else {
            crate::compat::cpp_try!(self.names_.unqualified(
                scope.as_ref(),
                last.identifier().must(),
                LookupFilter::Ordinary,
            ))
        };
        Ok(!self.failed()
            && !found.ambiguous
            && found.binding.is_some_and(|binding| {
                binding.kind == BindingKind::Type || binding.kind == BindingKind::TypeAlias
            }))
    }
    pub(in super::super) fn member_access_expression(
        &self,
        expr: Node<'a, MemberExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let Some(mut object) =
            crate::compat::cpp_try!(self.typed_value(expr_ref.base.node(), scope))
        else {
            return Ok(None);
        };
        crate::compat::cpp_try!(
            self.check_temporary_destruction(Some(object), expr_ref.base_.location)
        );
        if expr_ref.op == TokenKind::OP_ARROW {
            let mut depth = 0;
            while object.r#type.get().must().unqualified_type().kind == TypeKind::Class {
                if depth == 64 {
                    return Err(Self::error(
                        self,
                        expr_ref.base_.location,
                        Message::new(c"operator-> chain too long"),
                    ));
                }
                let Some(next) = crate::compat::cpp_try!(self.arrow_operator(expr, object, scope))
                else {
                    return Ok(None);
                };
                object = next;
                depth += 1;
            }
        }
        let mut ty = object.r#type.get().must();
        if expr_ref.op == TokenKind::OP_ARROW {
            let pointer = crate::compat::cpp_try!(self.decayed(object));
            if !IsPointer(pointer) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    expr_ref.base_.location,
                    Message::new(c"-> requires a pointer to a class"),
                    false,
                ));
                return Ok(None);
            }
            crate::compat::cpp_try!(self.convert_operand(expr_ref.base.node().must(), pointer));
            ty = pointer.element_type().must();
        }
        let name = expr_ref.member.get().must();
        let last = name.get().last_component();
        if last.kind == NameComponentKind::Destructor {
            return self.destructor_access(expr, ty, scope);
        }
        let Some(cls) = ClassOfRef(ty) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"member access on a non-class"),
                false,
            ));
            return Ok(None);
        };
        if (!crate::compat::cpp_try!(self.require_complete(Some(cls))) || cls.scope.is_null())
            && (cls.scope.is_null()
                || (!NamesThis(expr) && !Self::encloses(cls.scope.get(), Some(scope.as_ref()))))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr_ref.base_.location,
                Message::new(c"member access on an incomplete class"),
                true,
            ));
            return Ok(None);
        }
        if !cls.complete.get() {
            self.incomplete_classes_seen_
                .set(self.incomplete_classes_seen_.get().wrapping_add(1));
        }
        if last.kind == NameComponentKind::Conversion && !last.has_arguments {
            return self.conversion_member(expr, object, cls, ty, scope);
        }
        if last.kind != NameComponentKind::Identifier && last.kind != NameComponentKind::Operator {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"operator, template and special member names are not supported here"),
            ));
        }
        let qualifier = if name.qualified() {
            crate::compat::cpp_try!(self.member_qualifier(name, cls, scope))
        } else {
            Some(cls)
        };
        let Some(qualifier) = qualifier else {
            return Ok(None);
        };
        let search = qualifier.scope.get().must();
        crate::compat::cpp_try!(
            self.implicit_members_for(search, Some(crate::compat::cpp_try!(self.name_key(last))),)
        );
        let key = crate::compat::cpp_try!(self.name_key(last));
        let result =
            crate::compat::cpp_try!(self.names_.qualified(search, key, LookupFilter::Ordinary));
        let Some(mut binding) = result.binding else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"no member of that name"),
                false,
            ));
            return Ok(None);
        };
        if result.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"ambiguous member name"),
                false,
            ));
            return Ok(None);
        }
        let mut functions = result.functions;
        if last.has_arguments {
            functions = Some(crate::compat::cpp_try!(
                self.member_templates(&result, name.location)
            ));
            if !self
                .member_callee_
                .get()
                .is_some_and(|callee| ptr::eq(callee.as_ptr(), expr.upcast().as_ptr()))
            {
                functions =
                    crate::compat::cpp_try!(self.explicit_specializations(last, functions, scope,));
            }
            let Some(resolved_functions) = functions else {
                return Ok(None);
            };
            binding = resolved_functions.get_same_link(|f| &f.binding).must();
        }
        let naming = search.entity.get_as::<ClassEntity>();
        self.naming_class_.set(naming);
        let named = binding.as_ref().entity.handle();
        let nonstatic = named.is_some_and(|entity| {
            (entity.kind() == EntityKind::Variable
                && entity.cast::<VariableEntity>().get().member.get())
                || (entity.kind() == EntityKind::Function
                    && entity.cast::<FunctionEntity>().get().member.get()
                    && !entity.cast::<FunctionEntity>().get().is_static.get())
        });
        if nonstatic
            && !crate::compat::cpp_try!(self.member_subobject(
                expr.upcast(),
                named.must(),
                cls,
                naming,
                name.location,
            ))
        {
            return Ok(None);
        }
        if binding.kind != BindingKind::Function {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                naming,
                Some(cls),
                Some(scope.as_ref()),
                name.location,
            ));
        }
        if expr_ref.op != TokenKind::OP_ARROW
            && (!nonstatic || named.must().kind() == EntityKind::Function)
        {
            crate::compat::cpp_try!(self.potential_use(
                expr_ref.base.node().must(),
                None,
                !nonstatic,
            ));
        }
        let object_view = ObjectView {
            ty,
            category: if expr_ref.op == TokenKind::OP_ARROW {
                ValueCategory::LValue
            } else {
                object.category()
            },
            potential_result: object.potential_result(),
        };
        self.member_of_object(expr.upcast(), object_view, binding, functions, false)
    }
    pub(in super::super) fn member_templates(
        &self,
        result: &LookupResult<'a>,
        location: u32,
    ) -> Result<ArenaNode<'a, FunctionList>, AnalyzerFailure> {
        let mut head: Option<ArenaNode<'a, FunctionList>> = None;
        let mut tail: Option<ArenaNode<'a, FunctionList>> = None;
        let mut node = if result
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            result.functions
        } else {
            None
        };
        while let Some(current) = node {
            let binding = current.get_same_link(|f| &f.binding).must();
            if !binding
                .as_ref()
                .entity
                .get_as::<FunctionEntity>()
                .must()
                .templated
                .get()
            {
                node = current.get_same_link(|f| &f.next);
                continue;
            }
            let item = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                crate::compat::arena_link::SameArenaLink::null(),
                crate::compat::arena_link::SameArenaLink::null(),
            )));
            item.set_same_link(|f| &f.binding, Some(binding));
            if let Some(prev) = tail {
                prev.set_same_link(|f| &f.next, Some(item));
            } else {
                head = Some(item);
            }
            tail = Some(item);
            node = current.get_same_link(|f| &f.next);
        }
        let Some(head) = head else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a template-id names no member function template"),
            ));
        };
        Ok(head)
    }
    pub(in super::super) fn conversion_member(
        &self,
        expr: Node<'a, MemberExpr>,
        object: &'a ExprFacts,
        cls: &'a ClassEntity,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let name = expr_ref.member.get().must();
        let naming = if name.qualified() {
            crate::compat::cpp_try!(self.member_qualifier(name, cls, scope))
        } else {
            Some(cls)
        };
        let Some(naming) = naming else {
            return Ok(None);
        };
        let Some(target) = crate::compat::cpp_try!(
            self.type_id(name.get().last_component().conversion().must().get(), scope,)
        ) else {
            return Ok(None);
        };
        let Some(functions) = crate::compat::cpp_try!(self.conversion_lookup(
            naming,
            target.canonical_type(),
            name.location,
        )) else {
            return Ok(None);
        };
        let functions_ref = functions.as_ref();
        let first_binding_node = functions.get_same_link(|f| &f.binding).must();
        let first_binding = first_binding_node.as_ref();
        let first = first_binding.entity.handle().must();
        let first_owner = first.get().owner.get();
        let mut shared = true;
        let mut node = functions_ref.next.get();
        while let Some(current) = node
            && shared
        {
            let owner = current.binding.get().must().entity.get().must().owner.get();
            shared = match (owner, first_owner) {
                (Some(a), Some(b)) => ptr::eq(a, b),
                (None, None) => true,
                _ => false,
            };
            node = current.next.get();
        }
        if shared
            && !crate::compat::cpp_try!(self.member_subobject(
                expr.upcast(),
                first,
                cls,
                Some(naming),
                name.location,
            ))
        {
            return Ok(None);
        }
        self.naming_class_.set(Some(naming));
        let object_view = ObjectView {
            ty,
            category: if expr_ref.op == TokenKind::OP_ARROW {
                ValueCategory::LValue
            } else {
                object.category()
            },
            potential_result: object.potential_result(),
        };
        self.member_of_object(
            expr.upcast(),
            object_view,
            first_binding_node,
            Some(functions),
            false,
        )
    }
    pub(in super::super) fn arrow_operator(
        &self,
        expr: Node<'a, MemberExpr>,
        object: &'a ExprFacts,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        let location = expr_ref.base_.location;
        let cls = ClassOfRef(object.r#type.get().must());
        if !crate::compat::cpp_try!(self.require_complete(cls))
            || cls.is_none_or(|c| c.scope.is_null())
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"-> on an object of incomplete class type"),
                true,
            ));
            return Ok(None);
        }
        let cls = cls.must();
        let key = crate::compat::cpp_try!(self.operator_key(TokenKind::OP_ARROW)).must();
        let found = crate::compat::cpp_try!(self.names_.qualified(
            cls.scope.get().must(),
            key,
            LookupFilter::Ordinary,
        ));
        if found
            .binding
            .is_none_or(|binding| binding.kind != BindingKind::Function)
            || found.ambiguous
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(if found.ambiguous {
                    c"ambiguous member name"
                } else {
                    c"-> requires a pointer or an object of a class with operator->"
                }),
                false,
            ));
            return Ok(None);
        }
        let mut components =
            crate::compat::cpp_try!(self.arena_.alloc_zeroed_draft_slice::<NameComponent>(1));
        components.as_mut_slice()[0].update_tagged_head(
            |c| &c.head,
            |h| {
                h.kind = NameComponentKind::Operator;
                h.op = TokenKind::OP_ARROW;
                h.location = location;
            },
        );
        let components = components.publish();
        let mut arena = self.arena_.as_discard_arena();
        let mut name = crate::compat::cpp_try!(arena.alloc_zeroed::<Name>());
        name.set_list(|n| &n.components, components);
        name.set(|n| &n.location, location);
        let name = name.publish_ref();
        let mut callee = crate::compat::cpp_try!(arena.alloc_zeroed::<MemberExpr>());
        callee
            .sub_mut(|m| &m.base_)
            .set(|e| &e.kind, ExprKind::Member);
        callee.sub_mut(|m| &m.base_).set(|e| &e.location, location);
        callee.set(|m| &m.op, TokenKind::OP_DOT);
        callee.set_link_node(|m| &m.base, expr_ref.base.node());
        callee.set_ref(|m| &m.member, Some(name));
        let callee = callee.publish_derived();
        let mut call = crate::compat::cpp_try!(arena.alloc_zeroed::<CallExpr>());
        call.sub_mut(|c| &c.base_).set(|e| &e.kind, ExprKind::Call);
        call.sub_mut(|c| &c.base_).set(|e| &e.location, location);
        call.set_link_node(|c| &c.callee, Some(callee.upcast()));
        let call = call.publish_derived();
        let found_functions = found.functions;
        let object_view = ObjectView {
            ty: object.r#type.get().must(),
            category: object.category(),
            potential_result: object.potential_result(),
        };
        crate::compat::cpp_try!(self.member_of_object(
            callee.upcast(),
            object_view,
            found.binding.must(),
            found_functions,
            false,
        ));
        self.expression_scope_.set(Some(scope));
        self.adl_functions_.clear();
        let result = crate::compat::cpp_try!(self.resolved_call(
            call,
            found_functions.map(ArenaNode::as_in_arena),
            Some(DraftView::from_ref(object)),
            false,
            Some(cls),
            false,
            None,
        ));
        self.arena_
            .set_ast_link_node(expr, |m| &m.base, Some(call.upcast()));
        Ok(result)
    }
    pub(in super::super) fn member_qualifier(
        &self,
        name: RefNode<'a, Name>,
        cls: &'a ClassEntity,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let name_ref = name.get();
        let mut named = if name_ref.global {
            let global = self.graph_.global_node().map(ArenaNode::as_graph_ref);
            NamePrefix {
                scope: global,
                entity: global.and_then(|g| g.get().entity.handle()),
                dependent: None,
            }
        } else {
            NamePrefix::empty()
        };
        let components = name_ref.components.as_slice();
        let mut i = 0usize;
        while i + 1 < components.len() {
            let component = &components[i];
            if component.kind != NameComponentKind::Identifier {
                return Err(Self::error(
                    self,
                    name_ref.location,
                    Message::new(c"unsupported qualified member name"),
                ));
            }
            let ident = component.identifier().must();
            let prefix = if named.entity.is_some() {
                crate::compat::cpp_try!(self.lookup_in(&named, ident, LookupFilter::Prefix))
            } else {
                let mut prefix = crate::compat::cpp_try!(self.names_.qualified(
                    cls.scope.get().must(),
                    ident,
                    LookupFilter::Prefix,
                ));
                if let Some(binding) = prefix.binding
                    && !prefix.ambiguous
                {
                    crate::compat::cpp_try!(Self::check_access(
                        self,
                        Some(binding.as_ref()),
                        Some(cls),
                        None,
                        Some(scope_ref),
                        name_ref.location,
                    ));
                } else if !prefix.found() {
                    prefix = crate::compat::cpp_try!(self.names_.unqualified(
                        scope_ref,
                        ident,
                        LookupFilter::Prefix,
                    ));
                }
                if self.failed() {
                    return Ok(None);
                }
                prefix
            };
            let Some(binding_ref) = prefix.binding else {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    name_ref.location,
                    Message::new(c"undeclared name in a member access"),
                    false,
                ));
                return Ok(None);
            };
            let mut binding = binding_ref.as_ref();
            if component.has_arguments {
                let specialized = crate::compat::cpp_try!(self.template_id_binding(
                    binding_ref,
                    component,
                    scope
                ));
                if self.failed() {
                    return Ok(None);
                }
                let Some(specialized) = specialized else {
                    return Err(Self::error(
                        self,
                        component.location,
                        Message::new(
                            c"a template-id in a nested-name-specifier that names no class template",
                        ),
                    ));
                };
                binding = specialized.as_ref();
            }
            named = crate::compat::cpp_try!(self.scope_of_binding(binding, name_ref.location));
            if self.failed() {
                return Ok(None);
            }
            i += 1;
        }
        let mut base = named
            .entity
            .filter(|entity| entity.kind() == EntityKind::Class)
            .map(|entity| entity.cast::<ClassEntity>().get());
        let last = name_ref.last_component();
        if let Some(entity) = named.entity
            && entity.kind() == EntityKind::Enum
            && last.kind == NameComponentKind::Identifier
            && !last.has_arguments
        {
            // An unscoped member enumerator also belongs to the enclosing class.
            let enumeration = entity.cast::<EnumEntity>().get();
            let value = crate::compat::cpp_try!(self.lookup_in(
                &named,
                last.identifier().must(),
                LookupFilter::Ordinary,
            ));
            if !enumeration.scoped.get()
                && enumeration.base.owner.get().must().kind == ScopeKind::Class
                && value
                    .binding
                    .is_some_and(|binding| binding.kind == BindingKind::Enumerator)
            {
                base = enumeration
                    .base
                    .owner
                    .get()
                    .must()
                    .entity
                    .get_as::<ClassEntity>();
            }
        }
        if base.is_none()
            || (!ptr::eq(base.unwrap(), cls)
                && !crate::compat::cpp_try!(self.conversions().is_base_of(base, Some(cls))))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name_ref.location,
                Message::new(c"qualified member name does not name a base class"),
                false,
            ));
            return Ok(None);
        }
        Ok(base)
    }
    pub(in super::super) fn scalar_destructor_name(
        &self,
        name: RefNode<'a, Name>,
        object: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<LookupResult<'a>, AnalyzerFailure> {
        let name_ref = name.get();
        let components = name_ref.components.as_slice();
        if components.len() < 2 {
            return Err(Self::error(
                self,
                name_ref.location,
                Message::new(c"a qualified scalar destructor name requires a type qualifier"),
            ));
        }
        let ty = crate::compat::cpp_try!(self.lookup_name_prefix(
            name_ref,
            components.len() - 1,
            scope,
            LookupFilter::Elaborated,
        ));
        let context = self.last_prefix_.get().scope;
        if self.failed() {
            return Ok(LookupResult::default());
        }
        let bound_type = if let Some(b) = ty.binding {
            crate::compat::cpp_try!(self.binding_type(b.as_ref(), name_ref.location))
        } else {
            None
        };
        if !ptr::eq(
            bound_type.must().unqualified_type(),
            object.unqualified_type(),
        ) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name_ref.location,
                Message::new(c"the pseudo-destructor qualifier does not name the object's type"),
                false,
            ));
            return Ok(LookupResult::default());
        }
        let identifier = name_ref.last_component().identifier().must();
        let result = if let Some(context) = context {
            crate::compat::cpp_try!(self.names_.qualified(
                context.get(),
                identifier,
                LookupFilter::Elaborated,
            ))
        } else {
            crate::compat::cpp_try!(self.names_.unqualified(
                scope.as_ref(),
                identifier,
                LookupFilter::Elaborated,
            ))
        };
        if result.ambiguous {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                name_ref.location,
                Message::new(c"ambiguous type in a pseudo-destructor name"),
                false,
            ));
            return Ok(LookupResult::default());
        }
        if let Some(binding) = result.binding
            && self.semantic()
            && (self.template_depth_.get() == 0
                || Self::InstanceMemberTemplate(Some(scope.as_ref())))
        {
            if let Some(context) = context
                && context.kind == ScopeKind::Class
            {
                crate::compat::cpp_try!(Self::check_access(
                    self,
                    Some(binding.as_ref()),
                    context.get().entity.get_as::<ClassEntity>(),
                    None,
                    Some(scope.as_ref()),
                    name_ref.location,
                ));
            } else if context.is_none() {
                crate::compat::cpp_try!(Self::check_unqualified_access(
                    self,
                    binding.as_ref(),
                    Some(scope.as_ref()),
                    name_ref.location,
                ));
            }
        }
        Ok(result)
    }
}
