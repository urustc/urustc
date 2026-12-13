use super::*;

struct BodyAnalysis<'a> {
    function_node: ArenaNode<'a, FunctionEntity>,
    scope: ArenaNode<'a, Scope>,
    body_ref: &'a FunctionBody,
    body_stmt: Option<Node<'a, CompoundStmt>>,
    body_location: u32,
    is_pattern: bool,
    has_context: bool,
    shared: bool,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn function_body(
        &self,
        function_node: ArenaNode<'a, FunctionEntity>,
        mut ty: &'a Type,
        parameters: Option<RefNode<'a, ParameterClause>>,
        body: RefNode<'a, FunctionBody>,
        print: Option<ArenaNode<'a, Scope>>,
        parent: Option<ArenaNode<'a, Scope>>,
    ) -> Result<bool, AnalyzerFailure> {
        let function = function_node.as_ref();
        let lambda = self.pending_lambda_.get().filter(|&id| {
            self.lambda_frame_ref(id, |frame| {
                let call_ptr = frame.facts.must().as_ref().call.ptr().cast_const();
                call_ptr == ptr::from_ref(function)
                    || (frame.sealed && function.primary.ptr().cast_const() == call_ptr)
            })
            .unwrap_or(false)
        });
        if lambda.is_some() {
            self.pending_lambda_.set(None);
        }
        let saved_depth = self.class_depth_.get();
        self.class_depth_.set(0);
        let retained = if self.c_source_.get()
            && let Some(parameters) = parameters
        {
            self.graph_.c_parameter_scope_node(parameters.as_ptr())
        } else {
            None
        };
        let retained_parameters = retained.is_some();
        let label = function.label.as_cstr().map(BorrowedCStr::new);
        let scope = if let Some(scope) = retained {
            let scope_ref = scope.as_ref();
            scope.set_same_link(|s| &s.entity, Some(function_node.upcast()));
            scope.set_same_link(|s| &s.parent, parent);
            scope.set_cstr_link(|s| &s.label, label);
            Scope::set_dumped(scope_ref, true);
            Scope::set_guarded(scope_ref, false);
            if let Some(print) = print {
                Self::attach_scope_node(scope, print);
            }
            scope
        } else {
            self.new_scope_node(
                ScopeKind::Function,
                parent,
                print,
                Some(function_node.upcast()),
                label,
            )?
        };
        let scope_ref = scope.as_ref();
        function_node.set_same_link(|f| &f.scope, Some(scope));
        function_node.set_identity_link(|f| &f.body, Some(body.get()));
        if let Some(parameters) = parameters
            && !retained_parameters
        {
            crate::compat::cpp_try!(
                self.declare_body_parameters(parameters, function, ty, scope, scope_ref)
            );
        }
        let body_ref = body.get();
        let body_stmt = body_ref.body.get();
        let body_location = body_stmt.map_or(0, |b| b.get().base_.location);
        let saved_demanding = self.demanding_.get();
        let saved_epoch = self.current_epoch_.get();
        let mut first_label = 0usize;
        let mut first_goto = 0usize;
        let is_pattern = self.semantic() && self.template_depth_.get() != 0;
        let maybe_context = if self.semantic() {
            if !is_pattern {
                crate::compat::cpp_try!(self.require_definition_types(ty, body_location));
            }
            let mut context = BodyContext::zeroed();
            context.function = Some(function);
            first_label = self.labels_.len();
            first_goto = self.gotos_.len();
            context.first_label = first_label;
            context.first_goto = first_goto;
            crate::compat::cpp_try!(self.initialize_body_context(
                &mut context,
                function_node,
                ty,
                lambda,
                is_pattern
            ));
            Some(context)
        } else {
            None
        };
        let run_body = |has_context: bool| -> Result<bool, AnalyzerFailure> {
            let declared_constexpr = function.is_constexpr.get();
            if function.defaulted.get()
                && function.is_operator.get()
                && super::super::token_kind_h::IsComparisonOperatorToken(
                    function.operator_token.get(),
                )
                && let Some(stmt) = body_stmt
                && stmt.get().items.is_empty()
                && self.template_depth_.get() == 0
                && self.semantic()
            {
                crate::compat::cpp_try!(self.comparison_body(function_node, stmt, scope));
                ty = function.base.r#type.get().must();
            }
            let coroutine = body_stmt.is_some_and(|b| {
                b.get().base_.function_body_syntax.get()
                    & super::super::ast_statements_h::kCoroutineOperation
                    != 0
            });
            if self.semantic() && coroutine {
                if let Some(lambda_id) = lambda {
                    let explicit_ce = self
                        .lambda_frame_ref(lambda_id, |frame| {
                            let expr = frame.expr.must().get();
                            expr.is_constexpr() || expr.is_consteval()
                        })
                        .must();
                    if !explicit_ce {
                        function.is_constexpr.set(false);
                        if has_context {
                            self.set_body_field(|b| &mut b.constexpr_lambda_ineligible, true);
                        }
                    }
                }
                if let Some(stmt) = body_stmt {
                    crate::compat::cpp_try!(self.check_coroutine_definition(function, stmt));
                }
            }
            if self.semantic() && !function.deleted.get() {
                crate::compat::cpp_try!(
                    self.check_constexpr_function(function, ty, body_location,)
                );
            }
            if function.is_constexpr.get()
                && !body_ref.try_block.is_null()
                && !self.cxx20_.get()
                && !AllowConstexprTry(self.positions_.get(), self.cxx14_.get(), body_location)?
            {
                return Err(Self::error(
                    self,
                    body_location,
                    Message::new(kConstexprTryExtension),
                ));
            }
            let home = if function
                .base
                .owner
                .get()
                .is_some_and(|o| o.kind == ScopeKind::Class)
            {
                function.base.owner.get()
            } else {
                print.map(ArenaNode::as_ref)
            };
            let shared = self.template_depth_.get() != 0
                && (function.templated.get() || Self::templated_class(home))
                && Self::WithinInstance(home);
            let analysis = BodyAnalysis {
                function_node,
                scope,
                body_ref,
                body_stmt,
                body_location,
                is_pattern,
                has_context,
                shared,
            };
            crate::compat::cpp_try!(self.analyze_function_statements(
                &analysis,
                coroutine,
                declared_constexpr
            ));
            self.finish_body_context(&analysis, first_label, first_goto)
        };
        let deducible = self.with_optional_body_context(maybe_context, run_body)?;
        self.demanding_.set(saved_demanding);
        self.current_epoch_.set(saved_epoch);
        self.class_depth_.set(saved_depth);
        Ok(deducible)
    }

    fn finish_body_context(
        &self,
        analysis: &BodyAnalysis<'a>,
        first_label: usize,
        first_goto: usize,
    ) -> Result<bool, AnalyzerFailure> {
        let BodyAnalysis {
            function_node,
            body_stmt,
            body_location,
            has_context,
            shared,
            ..
        } = *analysis;
        let function = function_node.as_ref();
        if has_context {
            if self.labels_.len() != first_label || self.gotos_.len() != first_goto {
                crate::compat::cpp_try!(self.check_gotos());
            }
            let (undeduced, deduced, placeholder, deduce_result, lambda_ctx) = self
                .with_body_ref(|b| {
                    (
                        b.undeduced,
                        b.deduced,
                        b.placeholder,
                        b.deduce_result,
                        b.lambda,
                    )
                })
                .must();
            let mut mutated_body = false;
            if undeduced && let Some(placeholder) = placeholder {
                if deduced {
                    crate::compat::cpp_try!(
                        self.deduce_function_result(function_node, placeholder)
                    );
                    mutated_body = true;
                }
            } else if placeholder.is_some() && !deduced && body_stmt.is_some() && !shared {
                crate::compat::cpp_try!(self.deduced_result(None, body_location, None));
                mutated_body = true;
            }
            let final_undeduced = if mutated_body {
                self.body_field(|b| &b.undeduced).unwrap_or(false)
            } else {
                undeduced
            };
            let deducible = !final_undeduced || !deduce_result;
            if self.cxx17_.get()
                && self.semantic()
                && self.template_depth_.get() == 0
                && let Some(lambda_id) = lambda_ctx
            {
                let explicit_constexpr = self
                    .lambda_frame_ref(lambda_id, |frame| frame.expr.must().get().is_constexpr())
                    .must();
                let body_snapshot = self.with_body_ref(|b| *b).must();
                crate::compat::cpp_try!(self.finish_constexpr_lambda(
                    function,
                    &body_snapshot,
                    explicit_constexpr,
                    body_location,
                ));
            }
            Ok(deducible)
        } else {
            Ok(true)
        }
    }

    fn analyze_function_statements(
        &self,
        analysis: &BodyAnalysis<'a>,
        coroutine: bool,
        declared_constexpr: bool,
    ) -> Result<(), AnalyzerFailure> {
        let BodyAnalysis {
            function_node,
            scope,
            body_ref,
            body_stmt,
            body_location,
            is_pattern,
            has_context,
            shared,
        } = *analysis;
        let function = function_node.as_ref();
        let scope_ref = scope.as_ref();
        if !shared
            && function.constructor.get()
            && has_context
            && !is_pattern
            && let Some(owner_scope) = function.base.owner.get()
            && let Some(cls) = owner_scope.entity.get_as::<ClassEntity>()
        {
            let planned = if self.deferring_reserved_.get() != 0
                && let Some(ctor_init) = body_ref.ctor_initializer.get()
            {
                crate::compat::cpp_try!(self.deferrable_plan(
                    function_node,
                    cls,
                    ctor_init,
                    scope,
                    body_location,
                ))
            } else {
                crate::compat::cpp_try!(self.constructor_plan(
                    function_node.as_in_arena(),
                    cls,
                    body_ref.ctor_initializer.get(),
                    Some(scope),
                    body_location,
                ));
                true
            };
            if planned {
                crate::compat::cpp_try!(self.check_constexpr_constructor(function, body_location));
                if function.delegate.is_null() && self.deferring_reserved_.get() != 0 {
                    let union_class = cls.key.get() == TokenKind::KW_UNION;
                    let mut i = 0;
                    while i < function.init_count() {
                        let init_item = &function.init_slice()[i as usize];
                        crate::compat::cpp_try!(self.check_initializer_destruction(
                            init_item,
                            cls,
                            Some(scope_ref),
                            body_location,
                            union_class,
                        ));
                        i += 1;
                    }
                }
            }
        } else if !shared
            && function
                .base
                .name
                .borrow()
                .map_or(ptr::null(), ptr::from_ref)
                == self
                    .destructor_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref)
            && function.member.get()
            && has_context
            && !is_pattern
            && let Some(owner_cls) = function
                .base
                .owner
                .get()
                .and_then(|o| o.entity.get_as::<ClassEntity>())
        {
            crate::compat::cpp_try!(self.check_subobject_destruction(
                owner_cls,
                Some(scope_ref),
                body_location,
            ));
        } else if !shared && let Some(ctor_init) = body_ref.ctor_initializer.get() {
            for init in ctor_init.get().initializers.as_slice() {
                for arg in init.arguments.iter() {
                    crate::compat::cpp_try!(self.expression(arg.get(), scope, init.pack));
                }
                if let Some(list) = init.list.get() {
                    crate::compat::cpp_try!(self.expression_walk(
                        Some(list.upcast()),
                        scope,
                        false,
                    ));
                }
            }
        }
        if let Some(stmt) = body_stmt
            && !shared
        {
            let check_c_inline = self.c_source_.get()
                && !self.c_before_c99_.get()
                && self.semantic()
                && function.is_inline.get()
                && !function.internal_linkage.get()
                && !function.c_external_definition().get()
                && !function.gnu_inline().get();
            let run_body_stmt = || -> Result<(), AnalyzerFailure> {
                if self.semantic() && coroutine && has_context && !is_pattern {
                    let co = crate::compat::cpp_try!(self.analyze_coroutine(
                        function_node,
                        scope,
                        body_location,
                    ));
                    self.set_body_field(|b| &mut b.coroutine, co);
                }
                if !body_ref.try_block.is_null() && has_context {
                    self.set_body_field(|b| &mut b.try_parent, Some(scope));
                }
                if function.defaulted.get()
                    && function.is_operator.get()
                    && super::super::token_kind_h::IsComparisonOperatorToken(
                        function.operator_token.get(),
                    )
                {
                    crate::compat::cpp_try!(self.analyze_comparison_body(
                        function_node,
                        stmt,
                        scope,
                        declared_constexpr,
                    ));
                } else {
                    crate::compat::cpp_try!(self.compound(stmt, scope, true, false));
                }
                if self.deferring_reserved_.get() != 0 && self.deferred_reserved_call() {
                    Self::consume_deferred_call(self);
                    if has_context {
                        self.set_body_field(|b| &mut b.undeduced, true);
                    }
                    function.unanalyzed_body().set(true);
                }
                if let Some(try_block) = body_ref.try_block.get() {
                    if has_context {
                        self.update_body(|b| {
                            b.try_parent = None;
                            b.constructor_handlers = function.constructor.get();
                        });
                    }
                    crate::compat::cpp_try!(
                        self.handlers(try_block.get().handlers.as_slice(), scope,)
                    );
                    if has_context {
                        self.set_body_field(|b| &mut b.constructor_handlers, false);
                    }
                }
                Ok(())
            };
            let (res, constraint) = self.c_inline_constraint_.with_optional_frame_out(
                check_c_inline.then_some(CFunctionConstraint {
                    function,
                    location: 0,
                    definition_required: false,
                    message: None,
                }),
                run_body_stmt,
            );
            res?;
            if let Some(constraint) = constraint
                && constraint.message.is_some()
            {
                self.c_function_constraints_.push(constraint)?;
            }
        }

        Ok(())
    }

    fn initialize_body_context(
        &self,
        context: &mut BodyContext<'a>,
        function_node: ArenaNode<'a, FunctionEntity>,
        ty: &'a Type,
        lambda: Option<std::num::NonZeroU32>,
        is_pattern: bool,
    ) -> Result<(), AnalyzerFailure> {
        let function = function_node.as_ref();
        let mut outer_lambda_this: Option<(bool, bool, bool, bool)> = None;
        let mut handled_lambda = false;
        if !is_pattern {
            context.result = ty.element_type();
            let is_deducing = self
                .deducing_call_
                .get()
                .is_some_and(|f| ptr::eq(f, function));
            context.deduce_result = is_deducing || self.holds_auto(ty.element_type());
            context.placeholder = if !is_deducing && self.holds_auto(ty.element_type()) {
                ty.element_type()
            } else {
                None
            };
            context.lambda = lambda;
            if let Some(lambda_id) = lambda {
                handled_lambda = true;
                let (sealed, this_copied, this_member_ty, has_default, this_captured, is_mutable) =
                    self.lambda_frame_ref(lambda_id, |frame| {
                        let expr = frame.expr.must().get();
                        let this_member_ty = frame
                            .facts
                            .must()
                            .as_ref()
                            .this_member
                            .get()
                            .and_then(|m| m.base.r#type.get());
                        (
                            frame.sealed,
                            frame.this_copied,
                            this_member_ty,
                            expr.has_default(),
                            frame.this_captured,
                            expr.is_mutable(),
                        )
                    })
                    .must();
                if sealed {
                    if let Some(captured) = this_member_ty {
                        context.this_type = Some(if this_copied {
                            let qualified = self
                                .types_
                                .qualified(captured, captured.cv | ty.function_cv)?;
                            self.types_.pointer(qualified)?
                        } else {
                            captured
                        });
                    }
                } else {
                    outer_lambda_this = Some((has_default, this_captured, this_copied, is_mutable));
                }
            }
        } else {
            context.pattern = true;
            let scan_match = self.capture_scan_.get().and_then(|scan_id| {
                self.lambda_frame_ref(scan_id, |frame| {
                    if ptr::eq(
                        function.base.owner.ptr(),
                        frame.closure.must().as_ref().scope.ptr(),
                    ) {
                        let expr = frame.expr.must().get();
                        Some((
                            scan_id,
                            expr.has_default(),
                            frame.this_captured,
                            frame.this_copied,
                            expr.is_mutable(),
                        ))
                    } else {
                        None
                    }
                })
                .flatten()
            });
            if let Some((scan_id, has_default, this_captured, this_copied, is_mutable)) = scan_match
            {
                handled_lambda = true;
                context.lambda = Some(scan_id);
                outer_lambda_this = Some((has_default, this_captured, this_copied, is_mutable));
            }
        }
        if let Some((has_default, this_captured, this_copied, is_mutable)) = outer_lambda_this {
            if !self.body_.is_null() && (has_default || this_captured) {
                context.this_type = self.body_field(|b| &b.this_type).flatten();
                if let Some(this_type) = context.this_type
                    && this_copied
                {
                    let object = this_type.element_type().must();
                    let cv = if is_mutable { 0 } else { kConst };
                    let qualified = self.types_.qualified(object, object.cv | cv)?;
                    context.this_type = Some(self.types_.pointer(qualified)?);
                }
            }
        } else if !handled_lambda
            && function.member.get()
            && !function.is_static.get()
            && let Some(owner_scope) = function.base.owner.get()
            && let Some(owner_entity) = owner_scope.entity.get()
            && let Some(owner_cls) = owner_scope.entity.get_as::<ClassEntity>()
            && self
                .graph_
                .closure_call(ptr::from_ref(owner_cls))
                .is_none_or(|call| !ptr::eq(call, function))
        {
            let qualified = crate::compat::cpp_try!(
                self.types_
                    .qualified(owner_entity.r#type.get().must(), ty.function_cv)
            );
            context.this_type = Some(crate::compat::cpp_try!(self.types_.pointer(qualified)));
        }
        if !is_pattern {
            if function.inline_member.get() {
                self.demanding_.set(Some(function_node));
                self.demand_epoch_
                    .set(self.demand_epoch_.get().wrapping_add(1));
                self.current_epoch_.set(self.demand_epoch_.get());
            } else {
                self.demanding_.set(None);
                self.current_epoch_.set(self.root_epoch_.get());
            }
        }

        Ok(())
    }

    fn declare_body_parameters(
        &self,
        parameters: RefNode<'a, ParameterClause>,
        function: &'a FunctionEntity,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        scope_ref: &'a Scope,
    ) -> Result<(), AnalyzerFailure> {
        let mut pattern: Option<&'a Type> = None;
        let mut all_dependent;
        if function.instantiated.get() {
            let mut source = function;
            for _ in 0..64 {
                let next = if let Some(primary) = source.primary.get()
                    && !ptr::eq(primary, source)
                {
                    Some(primary)
                } else {
                    pattern_ref(source)
                };
                let Some(next) = next else {
                    break;
                };
                if ptr::eq(next, source) {
                    break;
                }
                source = next;
            }
            if !ptr::eq(source, function) {
                pattern = source.base.r#type.get().map(Type::canonical_type);
            }
            all_dependent = pattern.is_none_or(|p| p.param_count() != ty.param_count());
            if let Some(pattern) = pattern {
                let pattern_params = pattern.param_list();
                let mut i = 0;
                while i < ty.param_count() && !all_dependent {
                    all_dependent = pattern_params[i as usize].kind == TypeKind::Expansion;
                    i += 1;
                }
            }
        } else {
            all_dependent = self.names_.limit() != super::super::lookup_h::NameLookup::kNoLimit;
        }
        let parameters_ref = parameters.get();
        let declared = if parameters_ref.c_identifier_list {
            self.graph_.c_parameter_objects_slice(parameters.as_ptr())
        } else {
            None
        };
        if parameters_ref.c_identifier_list && declared.is_none() {
            use super::super::internal_error_h::InternalError;
            return Err(AnalyzerFailure::Internal(crate::compat::cpp_try!(
                InternalError::from_cstr(
                    c"missing C identifier-list parameter facts",
                    InternalError::kNoLocation,
                )
            )));
        }
        let ty_params = ty.param_list();
        let pattern_params = pattern.map(Type::param_list);
        for i in 0..ty.param_count() {
            let pt = ty_params[i as usize];
            let object_type = if let Some(declared) = declared {
                crate::compat::cpp_try!(self.parameter_object_type(declared[i as usize]))
            } else {
                pt
            };
            let p = parameters_ref
                .parameters
                .get(i)
                .and_then(|p| p.get())
                .must();
            let id = DeclaratorId(p.get().declarator.get());
            let name = id.and_then(|id| id.get().last_component().identifier());
            let parameter = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                EntityKind::Parameter,
                name,
                Some(scope),
                Some(object_type),
            ));
            parameter.as_ref().flags()[C_REGISTER_STORAGE].set(p.get().c_register_storage.get());
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Parameter,
                name,
                Some(parameter),
                Some(object_type),
            ));
            Scope::set_has_parameter_packs(
                scope_ref,
                Scope::has_parameter_packs(scope_ref) || pt.kind == TypeKind::Expansion,
            );
            let is_dependent = all_dependent
                || if let Some(pattern_params) = pattern_params {
                    self.dependent_type(pattern_params[i as usize])
                } else {
                    self.template_depth_.get() != 0 && self.dependent_type(pt)
                };
            Binding::set_dependent(binding.as_ref(), is_dependent);
            Self::print_in_node(scope, binding);
            let Some(name) = name else {
                continue;
            };
            if self.semantic() {
                crate::compat::cpp_try!(self.note_nothrow_target(
                    parameter.as_graph_ref(),
                    pt,
                    p.get().declarator.get(),
                    Some(scope),
                ));
            }
            if self.names_.find(scope_ref, name).is_some() {
                return Err(Self::error(
                    self,
                    id.must().get().location,
                    Message::new(c"duplicate parameter name"),
                ));
            }
            crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
        }

        Ok(())
    }

    pub(in super::super) fn compound(
        &self,
        body: Node<'a, CompoundStmt>,
        scope: ArenaNode<'a, Scope>,
        guarded: bool,
        handles: bool,
    ) -> Result<(), AnalyzerFailure> {
        let body_ref = body.get();
        let block = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Block,
            Some(scope),
            Some(scope),
            None,
            None,
        ));
        let block_ref = block.as_ref();
        Scope::set_guarded(block_ref, guarded);
        Scope::set_handles(block_ref, handles);
        Scope::set_selection_init(block_ref, body_ref.base_.selection_init);
        let has_switch = self.semantic() && self.has_switch();
        let initialized = if has_switch {
            self.switch_ref(|s| s.initialized).unwrap_or(0)
        } else {
            0
        };
        for stmt in body_ref.items.iter() {
            crate::compat::cpp_try!(self.statement(stmt, block));
        }
        if has_switch {
            self.switch_mut(|s| s.initialized = initialized);
        }
        Ok(())
    }
    pub(in super::super) fn substatement(
        &self,
        stmt: Option<Node<'a, Stmt>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let Some(stmt) = stmt else {
            return Ok(());
        };
        if self.c_before_c99_.get() {
            return self.statement(stmt, scope);
        }
        if let Some(compound) = stmt.downcast::<CompoundStmt>() {
            return self.compound(compound, scope, !stmt.selection_init, false);
        }
        let block = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Block,
            Some(scope),
            Some(scope),
            None,
            None,
        ));
        Scope::set_guarded(block.as_ref(), true);
        self.statement(stmt, block)
    }
    #[inline(never)]
    pub(in super::super) fn deferrable_expression(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if self.deferring_reserved_.get() == 0
            || self.body_field(|b| &b.pattern).unwrap_or(true)
            || expr.is_none()
        {
            crate::compat::cpp_try!(self.expression(expr, scope, false));
            return Ok(!self.failed());
        }
        if self.deferred_reserved_call() {
            return Ok(false);
        }
        let unevaluated = self.unevaluated_.get();
        crate::compat::cpp_try!(self.expression(expr, scope, false));
        if !self.deferred_reserved_call() {
            return Ok(true);
        }
        Self::consume_deferred_call(self);
        self.unevaluated_.set(unevaluated);
        self.body_field(|b| &b.function)
            .flatten()
            .must()
            .unanalyzed_body()
            .set(true);
        self.set_body_field(|b| &mut b.pattern, true);
        crate::compat::cpp_try!(self.expression(expr, scope, false));
        self.set_body_field(|b| &mut b.pattern, false);
        Ok(false)
    }
    pub(in super::super) fn condition_specifiers(
        &self,
        specifiers: &ListLink<DeclSpecifier>,
    ) -> Result<(), AnalyzerFailure> {
        for specifier in specifiers.as_slice() {
            if specifier.kind == DeclSpecKind::Class
                || (specifier.kind == DeclSpecKind::Enum
                    && specifier.enum_specifier().is_some_and(|e| e.get().has_body))
            {
                return Err(Self::error(
                    self,
                    specifier.location,
                    Message::new(c"a condition or range declaration cannot define a type"),
                ));
            }
            if specifier.kind != DeclSpecKind::Keyword {
                continue;
            }
            match specifier.keyword {
                TokenKind::KW_TYPEDEF
                | TokenKind::KW_FRIEND
                | TokenKind::KW_EXTERN
                | TokenKind::KW_STATIC
                | TokenKind::KW_REGISTER
                | TokenKind::KW_THREAD_LOCAL
                | TokenKind::KW_MUTABLE
                | TokenKind::KW_INLINE
                | TokenKind::KW_VIRTUAL
                | TokenKind::KW_EXPLICIT => {
                    return Err(Self::error(
                        self,
                        specifier.location,
                        Message::new(
                            c"a condition or range declaration requires a type-specifier or constexpr",
                        ),
                    ));
                }
                _ => {}
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn condition(
        &self,
        condition: &'a Condition,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(d) = condition.declaration.get() else {
            return self.deferrable_expression(condition.expression.get(), scope);
        };
        if self.deferring_reserved_.get() != 0 && self.deferred_reserved_call() {
            return Ok(false);
        }
        let d_ref = d.get();
        crate::compat::cpp_try!(self.condition_specifiers(&d_ref.specifiers));
        let mut s = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            d_ref.specifiers.view(),
            scope,
            &mut s,
            false,
            self.cxx17_.get(),
        ));
        if self.deferred_reserved_call() {
            return Ok(false);
        }
        let decl_loc = d_ref.declarator.get().must().get().location;
        if s.r#type.is_none() {
            return Err(Self::error(
                self,
                decl_loc,
                Message::new(c"condition declaration without a type"),
            ));
        }
        let mut init = crate::compat::cpp_try!(
            self.arena_
                .as_discard_arena()
                .alloc_zeroed::<InitDeclarator>()
        );
        init.set_ref(|i| &i.declarator, d_ref.declarator.get());
        init.set_ref(|i| &i.initializer, d_ref.initializer.get());
        let init = init.publish_ref();
        let saved = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        crate::compat::cpp_try!(self.declare_declarator(&s, init, scope, decl_loc));
        self.auto_deduced_.set(saved);
        self.arena_
            .set_ast_ref_link_graph(d, |decl| &decl.declared, init.get().declared.handle());
        Ok(!self.deferred_reserved_call())
    }
    #[inline(never)]
    pub(in super::super) fn handlers(
        &self,
        list: &'a [Handler],
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        if !self.exceptions_.get()
            && self.body_field(|b| &b.pattern) == Some(false)
            && !list.is_empty()
        {
            return Err(Self::error(
                self,
                list[0].body.get().must().get().base_.location,
                Message::new(c"catch is disabled by -fno-exceptions"),
            ));
        }
        let mut catch_all = false;
        for h in list {
            let body = h.body.get().must();
            let loc = body.get().base_.location;
            if catch_all {
                return Err(Self::error(
                    self,
                    loc,
                    Message::new(c"a handler after a `...` handler (15.3p5)"),
                ));
            }
            catch_all = h.exception.ellipsis;
            let block = crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::Block,
                Some(scope),
                Some(scope),
                None,
                None,
            ));
            let block_ref = block.as_ref();
            Scope::set_handles(block_ref, true);
            Scope::set_exception_handler(block_ref, true);
            let exception = &h.exception;
            if !exception.ellipsis {
                let mut s = Specifiers::zeroed();
                crate::compat::cpp_try!(self.specifiers(
                    exception.specifiers.view(),
                    block,
                    &mut s,
                    false,
                    false,
                ));
                if self.deferred_reserved_call() {
                    return Ok(());
                }
                if s.r#type.is_none()
                    || s.r#type
                        .is_some_and(|t| self.auto_placeholder_ref().is_some_and(|a| ptr::eq(t, a)))
                {
                    return Err(Self::error(
                        self,
                        loc,
                        Message::new(c"exception declaration without a type"),
                    ));
                }
                let info = crate::compat::cpp_try!(self.declarator(
                    exception.declarator.get().map(RefNode::get),
                    s.r#type,
                    block,
                    loc,
                    None,
                    super::super::analyzer_h::DeclaratorUse::Declaration,
                ));
                if self.semantic()
                    && self.template_depth_.get() == 0
                    && self.body_field(|b| &b.pattern) == Some(false)
                {
                    crate::compat::cpp_try!(self.exception_declaration(
                        RefNode::from_ref(exception),
                        &info,
                        block,
                        loc,
                    ));
                } else if let Some(info_name) = info.name {
                    let name = info_name.get().last_component().identifier().must();
                    let variable = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
                        EntityKind::Variable,
                        Some(name),
                        Some(block),
                        info.r#type,
                    ));
                    let binding = crate::compat::cpp_try!(self.new_binding_node(
                        BindingKind::Variable,
                        Some(name),
                        Some(variable.upcast()),
                        info.r#type,
                    ));
                    Self::print_in_node(block, binding);
                    crate::compat::cpp_try!(Self::declare_in(self, block, binding));
                    if let Some(info_type) = info.r#type {
                        Binding::set_dependent(binding.as_ref(), self.dependent_type(info_type));
                    }
                }
            }
            crate::compat::cpp_try!(self.compound(body, block, true, false));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn statement(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, stmt.location));
        let has_body = self.semantic() && !self.body_.is_null();
        let has_switch = has_body && self.has_switch();
        let initialized = if has_switch {
            self.switch_ref(|s| s.initialized).unwrap_or(0)
        } else {
            0
        };
        if self.deferring_reserved_.get() != 0 && has_body {
            if self.deferred_reserved_call() {
                return Ok(());
            }
            if !self.body_field(|b| &b.pattern).unwrap_or(true) {
                crate::compat::cpp_try!(self.deferrable_statement(stmt, scope));
            } else {
                crate::compat::cpp_try!(self.scoped_statement(stmt, scope, true));
            }
        } else {
            crate::compat::cpp_try!(self.scoped_statement(stmt, scope, has_body));
        }
        if has_switch
            && ChosenReading(stmt).kind != StmtKind::Declaration
            && stmt.kind != StmtKind::Case
            && stmt.kind != StmtKind::Default
            && stmt.kind != StmtKind::Labeled
        {
            self.switch_mut(|s| s.initialized = initialized);
        }
        Ok(())
    }
    pub(in super::super) fn deferrable_statement(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let unevaluated = self.unevaluated_.get();
        crate::compat::cpp_try!(self.scoped_statement(stmt, scope, true));
        if !self.deferred_reserved_call() {
            return Ok(());
        }
        Self::consume_deferred_call(self);
        self.unevaluated_.set(unevaluated);
        self.body_field(|b| &b.function)
            .flatten()
            .must()
            .unanalyzed_body()
            .set(true);
        self.set_body_field(|b| &mut b.pattern, true);
        crate::compat::cpp_try!(self.scoped_statement(stmt, scope, true));
        if !self.deferred_reserved_call() {
            self.set_body_field(|b| &mut b.pattern, false);
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn deferrable_plan(
        &self,
        constructor: ArenaNode<'a, FunctionEntity>,
        entity: &'a ClassEntity,
        list: RefNode<'a, CtorInitializer>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let saved_scope = self.expression_scope_.get();
        let saved_object = self.base_object_.get();
        let saved_initializing = self.initializing_.get();
        let unevaluated = self.unevaluated_.get();
        crate::compat::cpp_try!(self.constructor_plan(
            constructor.as_in_arena(),
            entity,
            Some(list),
            Some(scope),
            location,
        ));
        if !self.deferred_reserved_call() {
            return Ok(true);
        }
        Self::consume_deferred_call(self);
        self.expression_scope_.set(saved_scope);
        self.base_object_.set(saved_object);
        self.initializing_.set(saved_initializing);
        self.unevaluated_.set(unevaluated);
        self.set_body_field(|b| &mut b.pattern, true);
        for init in list.get().initializers.as_slice() {
            for arg in init.arguments.iter() {
                crate::compat::cpp_try!(self.expression(arg.get(), scope, false));
            }
            if let Some(list_expr) = init.list.get() {
                crate::compat::cpp_try!(self.expression_walk(
                    Some(list_expr.upcast()),
                    scope,
                    false,
                ));
            }
        }
        self.set_body_field(|b| &mut b.pattern, false);
        Ok(false)
    }
    pub(in super::super) fn scoped_statement(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
        has_body: bool,
    ) -> Result<(), AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        match stmt.kind {
            StmtKind::Compound => self.compound(stmt.cast::<CompoundStmt>(), scope, false, false),
            StmtKind::Expression => self.expression(
                stmt.cast::<ExpressionStmt>().get().expression.get(),
                scope,
                false,
            ),
            StmtKind::Asm => {
                if has_body && self.body_field(|b| &b.lambda).flatten().is_some() {
                    self.set_body_field(|b| &mut b.constexpr_lambda_ineligible, true);
                }
                let stmt = stmt.cast::<AsmStmt>();
                asm_analysis::enter(self, stmt, scope, |query| {
                    super::super::analyzer_asm_cpp::asm_statement(&query)
                })
            }
            StmtKind::Declaration => {
                let decl = stmt
                    .cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must();
                self.declaration(decl, scope)
            }
            StmtKind::If => self.analyze_if_statement(stmt, scope, has_body, scope_ref),
            StmtKind::Switch | StmtKind::While => {
                self.analyze_conditional_loop(stmt, scope, has_body, scope_ref)
            }
            StmtKind::Do => {
                let s_ref = stmt.cast::<DoStmt>().get();
                let block = if self.c_before_c99_.get() {
                    scope
                } else {
                    self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?
                };
                if has_body {
                    self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_add(1));
                }
                crate::compat::cpp_try!(self.substatement(s_ref.body.get(), block));
                if has_body {
                    self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_sub(1));
                }
                if crate::compat::cpp_try!(self.deferrable_expression(s_ref.condition.get(), block))
                    && has_body
                    && !self.body_field(|b| &b.pattern).unwrap_or(true)
                    && let Some(cond) = s_ref.condition.get()
                {
                    crate::compat::cpp_try!(self.convert_to_bool(cond));
                }
                Ok(())
            }
            StmtKind::For => self.analyze_for_statement(stmt, scope, has_body),
            StmtKind::RangeFor => self.range_for(stmt.cast::<RangeForStmt>(), scope),
            StmtKind::Case => {
                let s = stmt.cast::<CaseStmt>();
                let s_ref = s.get();
                let is_pattern = has_body && self.body_field(|b| &b.pattern).unwrap_or(false);
                let switch_info = if has_body {
                    self.switch_ref(|c| (c.r#type.is_some(), c.initialized, c.handled))
                } else {
                    None
                };
                if has_body && !is_pattern && switch_info.is_none_or(|(has_ty, _, _)| has_ty) {
                    crate::compat::cpp_try!(self.case_label(s, scope));
                } else {
                    if has_body {
                        let Some((_, initialized, switch_handled)) = switch_info else {
                            return Err(Self::error(
                                self,
                                stmt.location,
                                Message::new(c"case label outside a switch statement"),
                            ));
                        };
                        if initialized != 0 {
                            return Err(Self::error(
                                self,
                                stmt.location,
                                Message::new(c"case label bypasses a variable's initialization"),
                            ));
                        }
                        if switch_handled != self.body_field(|b| &b.handled).unwrap_or(0) {
                            return Err(Self::error(
                                self,
                                stmt.location,
                                Message::new(
                                    c"case label inside a try block, handler (15p2) or statement expression the switch encloses",
                                ),
                            ));
                        }
                    }
                    crate::compat::cpp_try!(self.expression(s_ref.value.get(), scope, false));
                    if let Some(end) = s_ref.range_end.get() {
                        self.expression(end.get().expression.get(), scope, false)?;
                    }
                }
                self.statement(s_ref.body.get().must(), scope)
            }
            StmtKind::Default => {
                if has_body {
                    let Some((has_default, initialized, switch_handled)) =
                        self.switch_ref(|c| (c.has_default, c.initialized, c.handled))
                    else {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(c"default label outside a switch statement"),
                        ));
                    };
                    if has_default {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(c"duplicate default label"),
                        ));
                    }
                    if initialized != 0 {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(c"default label bypasses a variable's initialization"),
                        ));
                    }
                    if switch_handled != self.body_field(|b| &b.handled).unwrap_or(0) {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(
                                c"default label inside a try block, handler (15p2) or statement expression the switch encloses",
                            ),
                        ));
                    }
                    self.switch_mut(|c| c.has_default = true);
                }
                self.statement(stmt.cast::<LabeledStmt>().get().body.get().must(), scope)
            }
            StmtKind::Labeled => {
                if has_body {
                    if self.body_field(|b| &b.lambda).flatten().is_some() {
                        self.set_body_field(|b| &mut b.constexpr_lambda_ineligible, true);
                    }
                    crate::compat::cpp_try!(
                        self.label_statement(stmt.cast::<LabeledStmt>(), scope_ref)
                    );
                }
                self.statement(stmt.cast::<LabeledStmt>().get().body.get().must(), scope)
            }
            StmtKind::Return => {
                if has_body
                    && self
                        .body_field(|b| &b.constructor_handlers)
                        .unwrap_or(false)
                {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(
                            c"a return statement in a handler of a constructor's function-try-block (15.3p14)",
                        ),
                    ));
                }
                let value_stmt = stmt.cast::<ValueStmt>().get();
                if has_body && !self.body_field(|b| &b.pattern).unwrap_or(true) {
                    return self.return_statement(value_stmt.value.get(), stmt.location, scope);
                }
                if has_body && self.body_field(|b| &b.deduce_result).unwrap_or(false) {
                    self.set_body_field(|b| &mut b.undeduced, true);
                }
                self.expression(value_stmt.value.get(), scope, false)
            }
            StmtKind::Throw => {
                let is_pattern = !has_body || self.body_field(|b| &b.pattern).unwrap_or(true);
                if !self.exceptions_.get() && !is_pattern {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(c"throw is disabled by -fno-exceptions"),
                    ));
                }
                let operand = stmt.cast::<ValueStmt>().get().value.get();
                if is_pattern {
                    return self.expression(operand, scope, false);
                }
                let Some(operand) = operand else {
                    return Ok(());
                };
                crate::compat::cpp_try!(self.throw_operand(operand, Some(scope), stmt.location));
                if self.deferred_reserved_call() {
                    return Ok(());
                }
                self.potentially_throwing_
                    .set(self.potentially_throwing_.get().wrapping_add(1));
                Ok(())
            }
            StmtKind::Try => {
                if !self.cxx20_.get() && has_body {
                    let (lambda_id, body_function) =
                        self.with_body_ref(|b| (b.lambda, b.function)).must();
                    if let Some(lambda_id) = lambda_id
                        && !self
                            .lambda_frame_ref(lambda_id, |f| f.expr.must().get().is_constexpr())
                            .must()
                    {
                        self.set_body_field(|b| &mut b.constexpr_lambda_ineligible, true);
                    } else if body_function.is_some_and(|function| function.is_constexpr.get())
                        && !AllowConstexprTry(
                            self.positions_.get(),
                            self.cxx14_.get(),
                            stmt.location,
                        )?
                    {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(kConstexprTryExtension),
                        ));
                    }
                }
                self.try_statement(stmt.cast::<TryStmt>(), scope)
            }
            StmtKind::Ambiguous => {
                let s = stmt.cast::<AmbiguousStmt>();
                let chosen = crate::compat::cpp_try!(self.ambiguous_reading(s, scope));
                s.get().chosen.set(chosen);
                self.scoped_statement(AmbiguousStmt::reading(s), scope, has_body)
            }
            StmtKind::Break => {
                if has_body && self.body_field(|b| &b.loops).unwrap_or(0) == 0 && !self.has_switch()
                {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(c"break outside a loop or switch statement"),
                    ));
                }
                Ok(())
            }
            StmtKind::Continue => {
                if has_body && self.body_field(|b| &b.loops).unwrap_or(0) == 0 {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(c"continue outside a loop"),
                    ));
                }
                Ok(())
            }
            StmtKind::Goto => {
                if has_body && self.body_field(|b| &b.lambda).flatten().is_some() {
                    self.set_body_field(|b| &mut b.constexpr_lambda_ineligible, true);
                }
                let jump = stmt.cast::<GotoStmt>().get();
                if let Some(target_expr) = jump.target.get() {
                    if self.semantic() && !has_body {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(c"computed goto requires a function body"),
                        ));
                    }
                    // A template's operand is typed where it is instantiated; a
                    // type dump checks its names only (as a throw's).
                    if !has_body || self.body_field(|b| &b.pattern).unwrap_or(true) {
                        return self.expression(Some(target_expr), scope, false);
                    }
                    // A deferred reserved builtin call (see deferrable_statement)
                    // leaves no target.
                    let Some(target) =
                        crate::compat::cpp_try!(self.typed(Some(target_expr), scope))
                    else {
                        return Ok(());
                    };
                    let ty = crate::compat::cpp_try!(self.decayed(target));
                    if ty.kind != TypeKind::Pointer || !ty.element_type().is_some_and(IsVoid) {
                        return Err(Self::error(
                            self,
                            stmt.location,
                            Message::new(c"computed goto requires a void pointer"),
                        ));
                    }
                    return Ok(());
                }
                if has_body {
                    crate::compat::cpp_try!(self.gotos_.push(PendingGoto {
                        label: jump.label.get().must(),
                        location: stmt.location,
                        scope: Some(scope_ref),
                        initialized: scope_ref.initialized.get(),
                    }));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn analyze_for_statement(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
        has_body: bool,
    ) -> Result<(), AnalyzerFailure> {
        let s_ref = stmt.cast::<ForStmt>().get();
        let block = if self.c_before_c99_.get() && s_ref.init_declaration.is_null() {
            scope
        } else {
            crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::Block,
                Some(scope),
                Some(scope),
                None,
                None,
            ))
        };
        if let Some(init_decl) = s_ref.init_declaration.get() {
            if self.c_source_.get() {
                let saved = self.c_for_initializer_.get();
                self.c_for_initializer_
                    .set(super::super::analyzer_h::CForInitializer {
                        scope: Some(block.as_ref()),
                        location: init_decl.location,
                    });
                crate::compat::cpp_try!(self.declaration(init_decl, block));
                self.c_for_initializer_.set(saved);
            } else {
                crate::compat::cpp_try!(self.declaration(init_decl, block));
            }
        } else {
            crate::compat::cpp_try!(self.deferrable_expression(s_ref.init_expression.get(), block));
        }
        if let Some(cond) = s_ref.condition.get()
            && crate::compat::cpp_try!(self.condition(cond.get(), block))
            && has_body
            && !self.body_field(|b| &b.pattern).unwrap_or(true)
        {
            crate::compat::cpp_try!(self.condition_to_bool(cond.get()));
        }
        crate::compat::cpp_try!(self.deferrable_expression(s_ref.iteration.get(), block));
        if has_body {
            self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_add(1));
        }
        crate::compat::cpp_try!(self.substatement(s_ref.body.get(), block));
        if has_body {
            self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_sub(1));
        }
        Ok(())
    }

    fn analyze_conditional_loop(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
        has_body: bool,
        scope_ref: &'a Scope,
    ) -> Result<(), AnalyzerFailure> {
        let s = stmt.cast::<ConditionalLoopStmt>();
        let s_ref = s.get();
        let block = if !self.c_before_c99_.get() {
            let b = self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?;
            let guarded = Scope::selection_init(scope_ref);
            Scope::set_guarded(b.as_ref(), guarded);
            b
        } else {
            scope
        };
        let typed = crate::compat::cpp_try!(self.condition(&s_ref.condition, block));
        if !has_body {
            return self.substatement(s_ref.body.get(), block);
        }
        if stmt.kind == StmtKind::While {
            if !self.body_field(|b| &b.pattern).unwrap_or(true) && typed {
                crate::compat::cpp_try!(self.condition_to_bool(&s_ref.condition));
            }
            self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_add(1));
            crate::compat::cpp_try!(self.substatement(s_ref.body.get(), block));
            self.modify_body_field(|b| &mut b.loops, |l| *l = l.wrapping_sub(1));
            return Ok(());
        }
        let switch_type = if self.body_field(|b| &b.pattern).unwrap_or(true) || !typed {
            None
        } else {
            Some(crate::compat::cpp_try!(
                self.switch_condition(&s_ref.condition)
            ))
        };
        let first_value = self.case_values_.len();
        let handled = self.body_field(|b| &b.handled).unwrap_or(0);
        let context = SwitchContext {
            r#type: switch_type,
            has_default: false,
            first_value,
            wide_values: Vec::new(),
            ranges: Vec::new(),
            initialized: 0,
            handled,
        };
        let (sub_res, mut context) =
            self.with_switch_statement_out(context, || self.substatement(s_ref.body.get(), block));
        sub_res?;
        let first = context.first_value;
        let has_dup_64 = self.case_values_.sort_tail_has_duplicate(first);
        if !context.wide_values.is_empty() {
            crate::compat::sort::sort(&mut context.wide_values, |x, y| x < y);
        }
        if has_dup_64 || context.wide_values.windows(2).any(|p| p[0] == p[1]) {
            return Err(Self::error(
                self,
                stmt.location,
                Message::new(c"duplicate case value"),
            ));
        }
        if !context.ranges.is_empty() {
            let mut kind = IntegralKind::new(0, false, false, false);
            IntegralKindOf(context.r#type.must(), &mut kind);
            let sign = if kind.is_signed { 1_u64 << 63 } else { 0 };
            for idx in first..self.case_values_.len() {
                let value = self.case_values_.at(idx);
                let key = u128::from(value ^ sign);
                crate::compat::vector::push(
                    &mut context.ranges,
                    CaseValueRange {
                        first: key,
                        last: key,
                    },
                )?;
            }
            for &value in &context.wide_values {
                let key = value ^ (u128::from(sign) << 64);
                crate::compat::vector::push(
                    &mut context.ranges,
                    CaseValueRange {
                        first: key,
                        last: key,
                    },
                )?;
            }
            crate::compat::sort::sort(&mut context.ranges, |a, b| a.first < b.first);
            for i in 1..context.ranges.len() {
                if context.ranges[i - 1].last >= context.ranges[i].first {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(c"overlapping case values"),
                    ));
                }
            }
        }
        self.case_values_.truncate(first);
        Ok(())
    }

    fn analyze_if_statement(
        &self,
        stmt: Node<'a, Stmt>,
        scope: ArenaNode<'a, Scope>,
        has_body: bool,
        scope_ref: &'a Scope,
    ) -> Result<(), AnalyzerFailure> {
        let s = stmt.cast::<IfStmt>();
        let s_ref = s.get();
        let block = if !self.c_before_c99_.get() {
            let b = self.new_scope_node(ScopeKind::Block, Some(scope), Some(scope), None, None)?;
            let guarded = Scope::selection_init(scope_ref);
            Scope::set_guarded(b.as_ref(), guarded);
            b
        } else {
            scope
        };
        let typed = crate::compat::cpp_try!(self.condition(&s_ref.condition, block));
        if has_body && !self.body_field(|b| &b.pattern).unwrap_or(true) && typed {
            crate::compat::cpp_try!(self.condition_to_bool(&s_ref.condition));
            if s_ref.is_constexpr {
                if !s_ref.condition.declaration.is_null() {
                    return Err(Self::error(
                        self,
                        stmt.location,
                        Message::new(c"`if constexpr` with a condition declaration"),
                    ));
                }
                let mut value = Constant::zero();
                crate::compat::cpp_try!(self.converted_constant(
                    s_ref.condition.expression.get(),
                    &mut value,
                    true,
                ));
                s_ref
                    .constexpr_value
                    .set(if value.bits != 0 { 2 } else { 1 });
            }
        }
        if s_ref.constexpr_value.get() != 1
            && let Some(branch) = s_ref.then_branch.get()
        {
            crate::compat::cpp_try!(self.substatement(Some(branch), block));
        }
        if s_ref.constexpr_value.get() != 2
            && let Some(branch) = s_ref.else_branch.get()
        {
            crate::compat::cpp_try!(self.substatement(Some(branch), block));
        }
        Ok(())
    }
    pub(in super::super) fn ambiguous_reading(
        &self,
        stmt: Node<'a, AmbiguousStmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<u8, AnalyzerFailure> {
        let stmt_ref = stmt.get();
        let mut category = ReadingCategory::Value;
        if !stmt_ref.dependent.get() {
            let orig_name = stmt_ref.name.get().must().get();
            let prefix_len = stmt_ref.component.wrapping_add(1) as usize;
            let prefix_components = &orig_name.components.as_slice()[..prefix_len];
            let member = &prefix_components[prefix_len - 1];
            if member.kind != NameComponentKind::Identifier {
                return Ok(0);
            }
            let found = if prefix_len == 1 {
                super::super::declaration_records_h::NamePrefix::empty()
            } else {
                crate::compat::cpp_try!(self.name_prefix(
                    orig_name.global,
                    prefix_components,
                    scope,
                    false,
                ))
            };
            if self.failed()
                || (prefix_len > 1 && found.dependent.is_none() && found.scope.is_none())
            {
                return Ok(0);
            }
            if found.dependent.is_some() {
                stmt_ref.dependent.set(true);
            } else {
                let result = if prefix_len == 1 {
                    crate::compat::cpp_try!(self.unqualified(
                        scope,
                        member.identifier().must(),
                        LookupFilter::Ordinary,
                    ))
                } else {
                    crate::compat::cpp_try!(self.lookup_in(
                        &found,
                        member.identifier().must(),
                        LookupFilter::Ordinary,
                    ))
                };
                let Some(binding) = result.binding else {
                    return Ok(0);
                };
                let mut is_template =
                    super::super::template_records_h::IsClassTemplate(Some(binding.as_ref()));
                let mut node = if binding.kind == BindingKind::Function {
                    result.functions.map(|f| f.as_ref())
                } else {
                    None
                };
                while let Some(cur) = node
                    && !is_template
                {
                    is_template = cur
                        .binding
                        .get()
                        .and_then(|b| b.entity.get_as::<FunctionEntity>())
                        .is_some_and(|f| f.templated.get());
                    node = cur.next.get();
                }
                category = if is_template {
                    ReadingCategory::Template
                } else if binding.kind == BindingKind::Type
                    || binding.kind == BindingKind::TypeAlias
                {
                    ReadingCategory::Type
                } else {
                    ReadingCategory::Value
                };
            }
        }
        for i in 0..stmt_ref.prefix.count() {
            if stmt_ref.prefix.category(i as usize) == category {
                return Ok(i);
            }
        }
        Ok(0)
    }
    pub(in super::super) fn label_statement(
        &self,
        stmt: Node<'a, LabeledStmt>,
        scope: &'a Scope,
    ) -> Result<(), AnalyzerFailure> {
        let stmt_ref = stmt.get();
        crate::compat::cpp_try!(self.labels_.push(PendingLabel {
            label: stmt_ref.label.get().must(),
            location: stmt_ref.base_.location,
            scope: Some(scope),
            initialized: scope.initialized.get(),
        }));
        Ok(())
    }
    pub(in super::super) fn bypasses_initialization(
        &self,
        jump: &PendingGoto<'a>,
        label: &PendingLabel<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        self.goto_chain_.clear();
        self.label_chain_.clear();
        let mut s = jump.scope;
        while let Some(cur) = s
            && cur.kind == ScopeKind::Block
        {
            crate::compat::cpp_try!(self.goto_chain_.push(cur));
            s = cur.parent.get();
        }
        s = label.scope;
        while let Some(cur) = s
            && cur.kind == ScopeKind::Block
        {
            crate::compat::cpp_try!(self.label_chain_.push(cur));
            s = cur.parent.get();
        }
        let mut g = self.goto_chain_.len();
        let mut l = self.label_chain_.len();
        while g > 0 && l > 0 && ptr::eq(self.goto_chain_.at(g - 1), self.label_chain_.at(l - 1)) {
            g -= 1;
            l -= 1;
        }
        for i in 0..l {
            if Scope::handles(self.label_chain_.at(i)) {
                return Err(Self::error(
                    self,
                    jump.location,
                    Message::new(c"goto into a try block, handler (15p2) or statement expression"),
                ));
            }
        }
        for i in (0..self.label_chain_.len()).rev() {
            let at_label = if i == 0 {
                label.initialized
            } else {
                self.label_chain_.at(i - 1).initialized_at_entry.get()
            };
            let mut at_goto = 0;
            if i >= l {
                let shared = g + (i - l);
                at_goto = if shared == 0 {
                    jump.initialized
                } else {
                    self.goto_chain_.at(shared - 1).initialized_at_entry.get()
                };
            }
            if at_label > at_goto {
                return Ok(true);
            }
        }
        Ok(false)
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn check_gotos(&self) -> Result<(), AnalyzerFailure> {
        let (first, first_goto) = self.with_body_ref(|b| (b.first_label, b.first_goto)).must();
        let mut labels = SwapVec::take(&self.labels_);
        crate::compat::sort::sort(&mut labels.vec[first..], |x, y| {
            let xi = x.label.id();
            let yi = y.label.id();
            if xi != yi {
                xi < yi
            } else {
                x.location < y.location
            }
        });
        let mut duplicate: Option<PendingLabel<'a>> = None;
        for i in first..labels.vec.len() {
            let label = labels.vec[i];
            if i != first
                && ptr::eq(labels.vec[i - 1].label, label.label)
                && duplicate.is_none_or(|d| label.location < d.location)
            {
                duplicate = Some(label);
            }
        }
        if let Some(d) = duplicate {
            return Err(Self::error(
                self,
                d.location,
                Message::new(c"duplicate label"),
            ));
        }
        let mut g = first_goto;
        while g < self.gotos_.len() {
            let jump = self.gotos_.at(g);
            let mut lo = first;
            let mut hi = labels.vec.len();
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if labels.vec[mid].label.id() < jump.label.id() {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            if lo == labels.vec.len() || !ptr::eq(labels.vec[lo].label, jump.label) {
                return Err(Self::error(
                    self,
                    jump.location,
                    Message::new(c"goto names no label of the function"),
                ));
            }
            let found = labels.vec[lo];
            if jump.scope.is_some()
                && crate::compat::cpp_try!(self.bypasses_initialization(&jump, &found))
            {
                return Err(Self::error(
                    self,
                    jump.location,
                    Message::new(c"goto bypasses a variable's initialization"),
                ));
            }
            g += 1;
        }
        labels.vec.truncate(first);
        drop(labels);
        self.gotos_.truncate(first_goto);
        Ok(())
    }
    pub(in super::super) fn condition_to_bool(
        &self,
        c: &'a Condition,
    ) -> Result<(), AnalyzerFailure> {
        let Some(d) = c.declaration.get() else {
            return self.convert_to_bool(c.expression.get().must());
        };
        let d_ref = d.get();
        let ty = d_ref
            .declared
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must();
        let mut conversion = ConversionDraft::zeroed();
        let operand_type = if ty.is_reference() {
            ty.element_type().must()
        } else {
            ty
        };
        let operand = Operand {
            r#type: Some(operand_type),
            category: ValueCategory::LValue,
            flags: 0,
        };
        let boolean = self.types_.fundamental_ref(FundamentalType::Bool).must();
        if !crate::compat::cpp_try!(self.conversions().implicit(
            &operand,
            boolean,
            true,
            &mut conversion,
        )) {
            let mut facts = DraftVal::<'a, ExprFacts>::zeroed();
            facts.set_link_ref(|f| &f.r#type, Some(operand_type));
            facts.as_ref().set_category(ValueCategory::LValue);
            let decl_loc = d_ref.declarator.get().must().get().location;
            if !crate::compat::cpp_try!(self.user_conversion(
                facts.as_view(),
                boolean,
                &mut conversion,
                true,
            )) {
                return Err(Self::error(
                    self,
                    decl_loc,
                    Message::new(c"condition is not contextually convertible to bool"),
                ));
            }
            crate::compat::cpp_try!(self.apply_user_conversion(
                facts.as_view(),
                &mut conversion,
                decl_loc,
            ));
        }
        let stored = crate::compat::cpp_try!(self.intern_conversion(&conversion));
        self.arena_
            .set_ast_ref_link(d, |decl| &decl.conversion, Some(stored));
        Ok(())
    }
    pub(in super::super) fn switch_condition(
        &self,
        c: &'a Condition,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let mut ty: &'a Type;
        let mut converter: Option<ArenaNode<'a, FunctionEntity>> = None;
        if let Some(d) = c.declaration.get() {
            let d_ref = d.get();
            ty = d_ref
                .declared
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must();
            if ty.is_reference() {
                ty = ty.element_type().must();
            }
            ty = ty.unqualified_type();
            let cls = ClassOfRef(ty);
            let mut object = DraftVal::<'a, ExprFacts>::zeroed();
            object.set_link_ref(|f| &f.r#type, Some(ty));
            object.as_ref().set_category(ValueCategory::LValue);
            if let Some(cls) = cls
                && let Some(found) = crate::compat::cpp_try!(self.unique_conversion(
                    cls,
                    IsIntegralOrEnumeration,
                    Some(object.as_view()),
                ))
            {
                converter = Some(found);
                let mut category = ValueCategory::PRValue;
                ty = Self::result_category(
                    found
                        .as_ref()
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type()
                        .must(),
                    &mut category,
                )
                .unqualified_type();
            }
        } else {
            let expr = c.expression.get().must();
            let facts = expr.get().facts.get().must();
            if let Some(cls) = ClassOfRef(facts.r#type.get().must())
                && let Some(found) = crate::compat::cpp_try!(self.unique_conversion(
                    cls,
                    IsIntegralOrEnumeration,
                    Some(DraftView::from_ref(facts)),
                ))
            {
                converter = Some(found);
                crate::compat::cpp_try!(self.convert_class_operand(expr, found));
            }
            let facts = expr.get().facts.get().must();
            ty = crate::compat::cpp_try!(self.decayed(facts));
        }
        if !IsIntegralType(ty) && ty.kind != TypeKind::Enum {
            return Err(Self::error(
                self,
                if let Some(d) = c.declaration.get() {
                    d.get().declarator.get().must().get().location
                } else {
                    c.expression.get().must().location
                },
                Message::new(c"switch condition is not of integral or enumeration type"),
            ));
        }
        let result = self.promoted(ty);
        if let Some(d) = c.declaration.get() {
            if converter.is_some() {
                let d_ref = d.get();
                let dt = d_ref
                    .declared
                    .get()
                    .must()
                    .entity
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                let mut facts = DraftVal::<'a, ExprFacts>::zeroed();
                facts.set_link_ref(
                    |f| &f.r#type,
                    Some(if dt.is_reference() {
                        dt.element_type().must()
                    } else {
                        dt
                    }),
                );
                facts.as_ref().set_category(ValueCategory::LValue);
                let decl_loc = d_ref.declarator.get().must().get().location;
                let mut conversion = ConversionDraft::zeroed();
                if !crate::compat::cpp_try!(self.user_conversion(
                    facts.as_view(),
                    result,
                    &mut conversion,
                    false,
                )) {
                    return Err(Self::error(
                        self,
                        decl_loc,
                        Message::new(c"switch condition is not of integral or enumeration type"),
                    ));
                }
                crate::compat::cpp_try!(self.apply_user_conversion(
                    facts.as_view(),
                    &mut conversion,
                    decl_loc,
                ));
                let stored = crate::compat::cpp_try!(self.intern_conversion(&conversion));
                self.arena_
                    .set_ast_ref_link(d, |decl| &decl.conversion, Some(stored));
            } else {
                let mut conversion = ConversionDraft::zeroed();
                let operand = Operand {
                    r#type: Some(ty),
                    category: ValueCategory::LValue,
                    flags: 0,
                };
                if crate::compat::cpp_try!(self.conversions().implicit(
                    &operand,
                    result,
                    false,
                    &mut conversion,
                )) {
                    let stored = crate::compat::cpp_try!(self.intern_conversion(&conversion));
                    self.arena_
                        .set_ast_ref_link(d, |decl| &decl.conversion, Some(stored));
                }
            }
        } else {
            let expr = c.expression.get().must();
            crate::compat::cpp_try!(self.convert_operand(expr, result));
        }
        Ok(result)
    }
    pub(in super::super) fn case_label(
        &self,
        stmt: Node<'a, CaseStmt>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let handled = self.body_field(|b| &b.handled).must();
        let stmt_ref = stmt.get();
        let loc = stmt_ref.base_.location;
        let Some((initialized, switch_handled, ty)) =
            self.switch_ref(|c| (c.initialized, c.handled, c.r#type))
        else {
            return Err(Self::error(
                self,
                loc,
                Message::new(c"case label outside a switch statement"),
            ));
        };
        if initialized != 0 {
            return Err(Self::error(
                self,
                loc,
                Message::new(c"case label bypasses a variable's initialization"),
            ));
        }
        if switch_handled != handled {
            return Err(Self::error(
                self,
                loc,
                Message::new(
                    c"case label inside a try block, handler (15p2) or statement expression the switch encloses",
                ),
            ));
        }
        let ty = ty.must();
        let mut kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(ty, &mut kind);
        let read_value = |expression: Node<'a, Expr>,
                          low: &std::cell::Cell<u64>,
                          high: &std::cell::Cell<u64>|
         -> Result<bool, AnalyzerFailure> {
            self.typed_value(Some(expression), scope)?;
            if self.deferred_reserved_call() {
                return Ok(false);
            }
            self.convert_to_scalar(expression, ty, false)?;
            let mut value = Constant::zero();
            let mut value_high = 0;
            let c_wide = self.c_source_.get()
                && (kind.bits > 64
                    || super::super::integral_arithmetic_h::IsWideIntegral(
                        expression.get().facts.get().must().r#type.get().must(),
                    ));
            self.integer_constant_expression(
                expression,
                Some(scope),
                &mut value,
                true,
                c_wide.then_some(&mut value_high),
                self.c_source_.get(),
            )?;
            self.convert_operand(expression, ty)?;
            if c_wide && kind.bits > 64 {
                let wide = super::super::integral_arithmetic_h::ConvertWideIntegral(
                    (u128::from(value_high) << 64) | u128::from(value.bits),
                    kind,
                );
                low.set(wide as u64);
                high.set((wide >> 64) as u64);
                return Ok(true);
            }
            if !self.c_source_.get()
                && value.r#type.must().kind != TypeKind::Enum
                && !Representable(&value, kind)
            {
                return Err(Self::error(
                    self,
                    expression.location,
                    Message::new(
                        c"case value narrowed by conversion to the switch condition's type",
                    ),
                ));
            } else if !super::super::integral_arithmetic_h::HeldAsWideConstant(&value, kind) {
                return Err(Self::error(
                    self,
                    expression.location,
                    Message::new(c"a 128-bit case value beyond the 64-bit constants evaluated"),
                ));
            }
            let bits = ConvertIntegral(value.bits, kind);
            low.set(bits);
            if kind.bits > 64 {
                high.set(super::super::constant_values_h::WideHigh(Some(ty), bits));
            }
            Ok(true)
        };
        if !read_value(
            stmt_ref.value.get().must(),
            &stmt_ref.converted,
            &stmt_ref.converted_high,
        )? {
            return Ok(());
        }
        if let Some(end) = stmt_ref.range_end.get() {
            let end_ref = end.get();
            if !read_value(
                end_ref.expression.get().must(),
                &end_ref.converted,
                &end_ref.converted_high,
            )? {
                return Ok(());
            }
            let key = |low: u64, high: u64| -> u128 {
                let sign = if kind.is_signed { 1_u64 << 63 } else { 0 };
                if kind.bits <= 64 {
                    return u128::from(low ^ sign);
                }
                (u128::from(high ^ sign) << 64) | u128::from(low)
            };
            let first = key(stmt_ref.converted.get(), stmt_ref.converted_high.get());
            let last = key(end_ref.converted.get(), end_ref.converted_high.get());
            if first > last {
                return Err(Self::error(self, loc, Message::new(c"empty case range")));
            }
            self.switch_mut(|c| {
                crate::compat::vector::push(&mut c.ranges, CaseValueRange { first, last })
            })
            .must()?;
        } else if self.c_source_.get() && kind.bits > 64 {
            let value = (u128::from(stmt_ref.converted_high.get()) << 64)
                | u128::from(stmt_ref.converted.get());
            self.switch_mut(|c| crate::compat::vector::push(&mut c.wide_values, value))
                .must()?;
        } else {
            self.case_values_.push(stmt_ref.converted.get())?;
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn return_statement(
        &self,
        value: Option<Node<'a, Expr>>,
        loc: u32,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let (mut result, body_function) = self.with_body_ref(|b| (b.result, b.function)).must();
        let mut void_result = result.is_none_or(IsVoid)
            || body_function.is_none_or(|f| {
                f.constructor.get()
                    || f.base.name.borrow().map_or(ptr::null(), ptr::from_ref)
                        == self
                            .destructor_key_
                            .get()
                            .map_or(ptr::null(), ptr::from_ref)
            });
        let Some(value) = value else {
            if self.body_field(|b| &b.deduce_result).must() {
                result = Some(crate::compat::cpp_try!(
                    self.deduced_result(None, loc, None,)
                ));
            }
            void_result = void_result || result.is_some_and(IsVoid);
            if !void_result {
                return Err(Self::error(
                    self,
                    loc,
                    Message::new(c"return without a value in a function returning a value"),
                ));
            }
            return Ok(());
        };
        if let Some(braced) = value.downcast::<BracedInitList>() {
            if self.body_field(|b| &b.deduce_result).must() {
                return Err(Self::error(
                    self,
                    value.location,
                    Message::new(c"a braced-init-list deduces no return type (7.1.6.4p7)"),
                ));
            }
            if void_result || result.is_none_or(|r| r.kind == TypeKind::Array) {
                return Err(Self::error(
                    self,
                    value.location,
                    Message::new(c"returning a braced-init-list for this result"),
                ));
            }
            let result_ty = result.must();
            if result_ty.unqualified_type().kind == TypeKind::Class {
                crate::compat::cpp_try!(self.list_argument(
                    braced,
                    result_ty,
                    scope,
                    value.location,
                ));
            } else {
                crate::compat::cpp_try!(self.list_initialize(braced, result_ty, scope, false));
            }
            return Ok(());
        }
        let Some(facts) = crate::compat::cpp_try!(self.typed(Some(value), scope)) else {
            return Ok(());
        };
        if self.body_field(|b| &b.deduce_result).must() {
            if !crate::compat::cpp_try!(self.check_resolved(value)) {
                return Ok(());
            }
            let deduced =
                crate::compat::cpp_try!(self.deduced_result(Some(facts), loc, Some(value),));
            result = Some(deduced);
            void_result = IsVoid(deduced);
        }
        if (void_result || result.is_some_and(|r| r.unqualified_type().kind == TypeKind::Class))
            && !crate::compat::cpp_try!(self.check_resolved(value))
        {
            return Ok(());
        }
        if void_result {
            if !facts.r#type.get().is_some_and(IsVoid) {
                return Err(Self::error(
                    self,
                    loc,
                    Message::new(c"return with a value in a function returning void"),
                ));
            }
            return Ok(());
        }
        let result_ty = result.must();
        if !self.c_source_.get() && result_ty.unqualified_type().kind == TypeKind::Class {
            let cls_handle = result_ty
                .unqualified_type()
                .entity
                .handle()
                .and_then(GraphRef::downcast::<ClassEntity>)
                .must();
            let cls = cls_handle.get();
            self.expression_scope_.set(Some(scope));
            if !crate::compat::cpp_try!(self.same_class_source(cls, value)) {
                if !self.names_automatic_object(value)
                    || !crate::compat::cpp_try!(self.move_return_conversion(value, result_ty))
                {
                    crate::compat::cpp_try!(self.convert_node(value, result_ty, false, false));
                }
                return Ok(());
            }
            let inner = WithoutParentheses(value).get().facts.get().must();
            let mut chosen = Candidate::zeroed();
            let as_rvalue = self.names_automatic_object(value)
                && crate::compat::cpp_try!(self.moves_from(cls, value, &mut chosen));
            let category = inner.category();
            if as_rvalue {
                inner.set_category(ValueCategory::XValue);
            }
            crate::compat::cpp_try!(self.record_copy(
                cls,
                (result_ty, value),
                loc,
                true,
                as_rvalue.then_some(&chosen),
                true,
            ));
            inner.set_category(category);
            return Ok(());
        }
        crate::compat::cpp_try!(self.convert_node(value, result_ty, false, false));
        Ok(())
    }
    pub(in super::super) fn move_return_conversion(
        &self,
        source: Node<'a, Expr>,
        result: &'a Type,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = source.get().facts.get().must();
        let mut view = DraftVal::<'a, ExprFacts>::copy_of(facts);
        view.as_ref().set_category(ValueCategory::XValue);
        let mut conversion = ConversionDraft::zeroed();
        if !crate::compat::cpp_try!(self.user_conversion(
            view.as_view(),
            result,
            &mut conversion,
            false,
        )) {
            return Ok(false);
        }
        let category = facts.category();
        facts.set_category(ValueCategory::XValue);
        crate::compat::cpp_try!(self.finish_conversion(source, &mut conversion, false));
        facts.set_category(category);
        Ok(true)
    }
    pub(in super::super) fn automatic_entity(expr: Node<'_, Expr>) -> Option<GraphRef<'_, Entity>> {
        let e = WithoutParentheses(expr);
        let entity = if e.kind == ExprKind::Id {
            e.get().facts.get().and_then(|f| f.entity.handle())
        } else {
            None
        }?;
        let entity_ref = entity.get();
        let entity_ty = entity_ref.r#type.get()?;
        if entity_ty.kind == TypeKind::LValueReference {
            return None;
        }
        let ty = if entity_ty.kind == TypeKind::RValueReference {
            entity_ty.element_type()?
        } else {
            entity_ty
        };
        if ty.cv & super::super::semantic_types_h::kVolatile != 0 || ty.kind == TypeKind::Function {
            return None;
        }
        if entity_ref.kind() == EntityKind::Parameter {
            return Some(entity);
        }
        if entity_ref.kind() != EntityKind::Variable
            || entity_ref
                .owner
                .get()
                .is_none_or(|owner| owner.kind != ScopeKind::Block)
        {
            return None;
        }
        let v = entity.downcast::<VariableEntity>()?.get();
        if !v.is_static.get()
            && !v.is_extern.get()
            && !v.is_thread_local().get()
            && !v.is_structured_binding()
        {
            Some(entity)
        } else {
            None
        }
    }
    pub(in super::super) fn names_automatic_object(&self, expr: Node<'a, Expr>) -> bool {
        let Some(entity) = Self::automatic_entity(expr) else {
            return false;
        };
        Self::encloses(
            self.body_field(|b| &b.function)
                .flatten()
                .must()
                .scope
                .get(),
            entity.get().owner.get(),
        )
    }
    pub(in super::super) fn moves_from(
        &self,
        entity: &'a ClassEntity,
        source: Node<'a, Expr>,
        chosen: &mut Candidate<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        struct RestoreCategory<'f> {
            facts: &'f ExprFacts,
            saved: ValueCategory,
        }
        impl Drop for RestoreCategory<'_> {
            fn drop(&mut self) {
                self.facts.set_category(self.saved);
            }
        }
        let inner = WithoutParentheses(source);
        let inner_facts = inner.get().facts.get().must();
        let _restore = RestoreCategory {
            facts: inner_facts,
            saved: inner_facts.category(),
        };
        inner_facts.set_category(ValueCategory::XValue);
        let arguments = [Some(inner)];
        let mut set = SwapVec::take(&self.overload_set_);
        set.vec.clear();
        crate::compat::cpp_try!(self.constructor_candidates(
            Some(entity),
            &arguments,
            ConstructionKind::Copy,
            &mut set.vec,
        ));
        let saved_direct = self.direct_class_.get();
        let saved_standard = self.standard_only_.get();
        self.direct_class_.set(None);
        self.standard_only_.set(false);
        let selected = !set.vec.is_empty()
            && crate::compat::cpp_try!(self.resolve_nodes(
                &arguments,
                &set.vec,
                None,
                chosen,
                Some(entity),
                false,
            )) == Resolution::Selected;
        self.direct_class_.set(saved_direct);
        self.standard_only_.set(saved_standard);
        Ok(selected)
    }
    pub(in super::super) fn statement_block(
        &self,
        expr: Node<'a, StatementExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let expr_ref = expr.get();
        let body = expr_ref.body.get().must();
        if !self.semantic() {
            return self.compound(body, scope, false, true);
        }
        if self.body_field(|b| &b.function).flatten().is_none() {
            return Err(Self::error(
                self,
                expr_ref.base_.location,
                Message::new(c"a statement expression outside a function body"),
            ));
        }
        self.modify_body_field(|b| &mut b.handled, |h| *h = h.wrapping_add(1));
        crate::compat::cpp_try!(self.compound(body, scope, false, true));
        self.modify_body_field(|b| &mut b.handled, |h| *h = h.wrapping_sub(1));
        Ok(())
    }
}
