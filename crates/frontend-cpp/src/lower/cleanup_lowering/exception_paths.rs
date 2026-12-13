use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn may_throw(&self, root: Option<Node<'u, Expr>>) -> Result<bool, EmissionFailure> {
        if !self.lowering_.exceptions() {
            return Ok(false);
        }
        let base = self.throw_scan_.len();
        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(root)));
        let mut found = false;
        while !found && self.throw_scan_.len() > base {
            let ThrowScanItem::Expr(Some(expr)) = self.throw_scan_.pop().must() else {
                continue;
            };
            let mut e = WithoutParentheses(expr);
            let mut facts = e.get().facts.get();
            if facts.is_some_and(|facts| facts.flags() & kFolded != 0) {
                continue;
            }
            if let Some(conversion) = facts.and_then(|facts| facts.conversion.borrow())
                && (crate::compat::cpp_try!(self.call_may_throw(conversion.constructor.borrow()))
                    || if let Some(after) = conversion.after.borrow() {
                        crate::compat::cpp_try!(self.call_may_throw(after.constructor.borrow()))
                    } else {
                        false
                    })
            {
                found = true;
                break;
            }
            if facts.is_some_and(|facts| facts.flags() & kImmediateValue != 0) {
                continue;
            }
            if let Some(f) = facts
                && f.flags() & kUserConverted != 0
            {
                if crate::compat::cpp_try!(self.call_may_throw(f.entity.get_as::<FunctionEntity>()))
                {
                    found = true;
                    break;
                }
                facts = f.original();
                if e.kind == ExprKind::Binary
                    && let Some(orig) = facts
                    && orig.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                        == kRewrittenComparison
                {
                    e = orig.replacement().must();
                    facts = e.get().facts.get();
                }
            }
            let operator_call = if let Some(f) = facts
                && f.flags() & kOperatorCall != 0
            {
                crate::compat::cpp_try!(self.call_may_throw(f.entity.get_as::<FunctionEntity>()))
            } else {
                false
            };
            match e.kind {
                ExprKind::Literal => {
                    found = if let Some(f) = facts
                        && f.flags() & kUserLiteral != 0
                    {
                        crate::compat::cpp_try!(
                            self.call_may_throw(f.entity.get_as::<FunctionEntity>())
                        )
                    } else {
                        false
                    };
                }
                ExprKind::Throw | ExprKind::Statement => found = true,
                ExprKind::Coroutine => {
                    crate::compat::cpp_try!(CoroutineEvaluations(
                        e.cast(),
                        facts,
                        &self.throw_scan_,
                    ));
                }
                ExprKind::Binary | ExprKind::Assign => {
                    found = operator_call;
                    let binary = e.cast::<BinaryExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(binary.right.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(binary.left.get()))
                    );
                }
                ExprKind::Conditional => {
                    let choice = e.cast::<ConditionalExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.else_expr.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.then_expr.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.condition.get()))
                    );
                }
                ExprKind::Unary | ExprKind::Postfix => {
                    found = operator_call;
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<UnaryExpr>().get().operand.get()
                    )));
                }
                ExprKind::Call => {
                    let call = e.cast::<CallExpr>().get();
                    if let Some(f) = facts
                        && f.flags() & (kIntrinsic | kPseudoDestructor) == 0
                    {
                        if f.flags() & kDirectCall == 0 {
                            found = true;
                        } else {
                            let function = f.entity.get_as::<FunctionEntity>().must();
                            found = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
                            if !function.default_arguments.is_null() {
                                let mut i = call.arguments.len();
                                while i < function
                                    .base
                                    .r#type
                                    .get()
                                    .must()
                                    .canonical_type()
                                    .param_count()
                                {
                                    let argument = crate::compat::cpp_try!(
                                        self.lowering_.default_argument(function, i)
                                    );
                                    crate::compat::cpp_try!(
                                        self.throw_scan_.push(ThrowScanItem::Expr(argument))
                                    );
                                    i = i.wrapping_add(1);
                                }
                            }
                        }
                    } else if let Some(f) = facts
                        && f.flags() & kIntrinsic != 0
                    {
                        let kind = Intrinsic(f.value() as u8);
                        found = kind == Intrinsic::CoroResume || kind == Intrinsic::CoroDestroy;
                    }
                    let callee = WithoutParentheses(call.callee.node().must());
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        if callee.kind == ExprKind::Member {
                            callee.cast::<MemberExpr>().get().base.node()
                        } else {
                            Some(callee)
                        },
                    )));
                    for &argument in call.arguments.as_nodes() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(argument))
                        );
                    }
                }
                ExprKind::FunctionalCast => {
                    let cast = e.cast::<FunctionalCastExpr>().get();
                    found = if let Some(f) = facts
                        && let Some(function) = f.entity.get_as::<FunctionEntity>()
                    {
                        crate::compat::cpp_try!(self.call_may_throw(Some(function)))
                    } else {
                        false
                    };
                    for &argument in cast.arguments.as_nodes() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(argument))
                        );
                    }
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(cast.braced.get().map(Node::upcast)))
                    );
                }
                ExprKind::Subscript => {
                    let subscript = e.cast::<SubscriptExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(subscript.index.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(subscript.base.get()))
                    );
                }
                ExprKind::Member => crate::compat::cpp_try!(self.throw_scan_.push(
                    ThrowScanItem::Expr(e.cast::<MemberExpr>().get().base.node())
                )),
                ExprKind::TypeTrait => {
                    if facts.is_some_and(|f| f.flags() & kDynamicType != 0) {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                            e.cast::<TypeTraitExpr>().get().operand.get()
                        )));
                    }
                }
                ExprKind::Cast => {
                    found = if let Some(f) = facts
                        && f.category() == ValueCategory::PRValue
                        && let Some(function) = f.entity.get_as::<FunctionEntity>()
                    {
                        crate::compat::cpp_try!(self.call_may_throw(Some(function)))
                    } else {
                        false
                    };
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<CastExpr>().get().operand.get()
                    )));
                }
                ExprKind::BracedInit => {
                    found = if let Some(f) = facts
                        && let Some(function) = f.entity.get_as::<FunctionEntity>()
                    {
                        crate::compat::cpp_try!(self.call_may_throw(Some(function)))
                    } else {
                        false
                    };
                    for &element in e.cast::<BracedInitList>().get().elements.as_nodes() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(element))
                        );
                    }
                }
                ExprKind::Delete => {
                    let entity = facts.and_then(|f| ClassOfRef(f.target().must()));
                    found = if let Some(entity) = entity
                        && let Some(destructor) = entity.destructor.get()
                        && !destructor.trivial.get()
                    {
                        crate::compat::cpp_try!(self.call_may_throw(Some(destructor)))
                    } else {
                        false
                    };
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<DeleteExpr>().get().operand.get()
                    )));
                }
                ExprKind::New => {
                    let allocation = e.cast::<NewExpr>();
                    let alloc_ref = allocation.get();
                    let f = facts.must();
                    found = crate::compat::cpp_try!(
                        self.call_may_throw(f.entity.get_as::<FunctionEntity>())
                    ) || crate::compat::cpp_try!(
                        self.call_may_throw(alloc_ref.constructor.get())
                    ) || crate::compat::cpp_try!(self.length_may_throw(allocation));
                    let placement = alloc_ref.placement.as_nodes();
                    for &argument in placement {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(argument))
                        );
                    }
                    let function = f.entity.get_as::<FunctionEntity>().must();
                    if !function.default_arguments.is_null() {
                        let first = (placement.len() as u32).wrapping_add(
                            if alloc_ref.implicit_alignment.get() != 0 {
                                2
                            } else {
                                1
                            },
                        );
                        for i in first
                            ..function
                                .base
                                .r#type
                                .get()
                                .must()
                                .canonical_type()
                                .param_count()
                        {
                            let default = crate::compat::cpp_try!(
                                self.lowering_.default_argument(function, i)
                            );
                            crate::compat::cpp_try!(
                                self.throw_scan_.push(ThrowScanItem::Expr(default))
                            );
                        }
                    }
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(alloc_ref.count.node()))
                    );
                    if let Some(init) = alloc_ref.initializer.get() {
                        let init = init.get();
                        if init.kind == InitializerKind::Parenthesized {
                            for &argument in init.arguments.as_nodes() {
                                crate::compat::cpp_try!(
                                    self.throw_scan_.push(ThrowScanItem::Expr(argument))
                                );
                            }
                        } else {
                            crate::compat::cpp_try!(
                                self.throw_scan_
                                    .push(ThrowScanItem::Expr(init.expression.get()))
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        self.throw_scan_.truncate(base);
        Ok(found)
    }
    pub fn initializer_may_throw(
        &self,
        init: Option<RefNode<'u, Initializer>>,
    ) -> Result<bool, EmissionFailure> {
        let Some(init) = init else {
            return Ok(false);
        };
        let init = init.get();
        if init.array_copy.get() {
            let source = array_copy_source(init);
            return Ok(crate::compat::cpp_try!(self.may_throw(source))
                || crate::compat::cpp_try!(self.may_throw(init.array_element.node())));
        }
        if init.kind == InitializerKind::Parenthesized {
            for &argument in init.arguments.as_nodes() {
                if crate::compat::cpp_try!(self.may_throw(argument)) {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
        self.may_throw(init.expression.get())
    }
    pub fn declarator_may_throw(
        &self,
        init: &'u super::super::ast_declarations_h::InitDeclarator,
    ) -> Result<bool, EmissionFailure> {
        let Some(binding) = init.declared.get() else {
            return Ok(false);
        };
        if binding.kind != super::super::semantic_graph_h::BindingKind::Variable {
            return Ok(false);
        }
        let entity = binding.entity.handle().must();
        let variable = entity.cast::<VariableEntity>();
        if variable.is_extern.get()
            || variable.base.owner.get().must().kind
                == super::super::semantic_graph_h::ScopeKind::Namespace
        {
            return Ok(false);
        }
        let ty = variable.get().base.r#type.get().must();
        if !ty.is_reference()
            && Self::object_class(ty).is_some()
            && crate::compat::cpp_try!(self.call_may_throw(variable.get().constructor.get()))
            && (!init.initializer.is_null()
                || !variable.get().constructor.get().must().trivial.get())
        {
            return Ok(true);
        }
        let resolved = super::super::binding_records_h::VariableInitializer(
            Some(entity),
            init.initializer.get().map(RefNode::get),
        )
        .map(RefNode::from_ref);
        self.initializer_may_throw(resolved)
    }
    pub(super) fn declaration_may_throw(
        &self,
        decl: Node<'u, Decl>,
    ) -> Result<bool, EmissionFailure> {
        let Some(simple) = decl.downcast::<SimpleDecl>() else {
            return Ok(false);
        };
        for declarator in simple.get().declarators.iter() {
            if crate::compat::cpp_try!(self.declarator_may_throw(declarator)) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    #[inline(never)]
    pub fn statement_may_throw(&self, stmt: Node<'u, Stmt>) -> Result<bool, EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        Ok(match stmt.kind {
            StmtKind::Compound => {
                for item in compound_statements(stmt.cast::<CompoundStmt>()) {
                    if crate::compat::cpp_try!(self.statement_may_throw(item)) {
                        return Ok(true);
                    }
                }
                false
            }
            StmtKind::Expression => {
                crate::compat::cpp_try!(
                    self.may_throw(stmt.cast::<ExpressionStmt>().get().expression.get())
                )
            }
            StmtKind::Ambiguous => {
                crate::compat::cpp_try!(
                    self.statement_may_throw(AmbiguousStmt::reading(stmt.cast::<AmbiguousStmt>()))
                )
            }
            StmtKind::Declaration => {
                let decl = stmt
                    .cast::<DeclarationStmt>()
                    .get()
                    .declaration
                    .get()
                    .must();
                crate::compat::cpp_try!(self.declaration_may_throw(decl))
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>().get();
                (if let Some(declaration) = branch.condition.declaration.get() {
                    crate::compat::cpp_try!(
                        self.initializer_may_throw(declaration.get().initializer.get())
                    )
                } else {
                    crate::compat::cpp_try!(self.may_throw(branch.condition.expression.get()))
                }) || (!LiveThen(branch).is_null()
                    && crate::compat::cpp_try!(
                        self.statement_may_throw(branch.then_branch.get().must())
                    ))
                    || (!LiveElse(branch).is_null()
                        && crate::compat::cpp_try!(
                            self.statement_may_throw(branch.else_branch.get().must())
                        ))
            }
            StmtKind::While | StmtKind::Switch => {
                let loop_ = stmt.cast::<ConditionalLoopStmt>().get();
                (if let Some(declaration) = loop_.condition.declaration.get() {
                    crate::compat::cpp_try!(
                        self.initializer_may_throw(declaration.get().initializer.get())
                    )
                } else {
                    crate::compat::cpp_try!(self.may_throw(loop_.condition.expression.get()))
                }) || crate::compat::cpp_try!(self.statement_may_throw(loop_.body.get().must()))
            }
            StmtKind::Do => {
                let loop_ = stmt.cast::<DoStmt>().get();
                crate::compat::cpp_try!(self.may_throw(loop_.condition.get()))
                    || crate::compat::cpp_try!(self.statement_may_throw(loop_.body.get().must()))
            }
            StmtKind::For => {
                let loop_ = stmt.cast::<ForStmt>().get();
                if let Some(init_declaration) = loop_.init_declaration.get() {
                    crate::compat::cpp_try!(self.check_stack(stmt.location));
                    if crate::compat::cpp_try!(self.declaration_may_throw(init_declaration)) {
                        return Ok(true);
                    }
                }
                let condition = match loop_.condition.get() {
                    Some(condition) => {
                        let condition = condition.get();
                        if let Some(declaration) = condition.declaration.get() {
                            crate::compat::cpp_try!(
                                self.initializer_may_throw(declaration.get().initializer.get())
                            )
                        } else {
                            crate::compat::cpp_try!(self.may_throw(condition.expression.get()))
                        }
                    }
                    None => false,
                };
                condition
                    || crate::compat::cpp_try!(self.may_throw(loop_.init_expression.get()))
                    || crate::compat::cpp_try!(self.may_throw(loop_.iteration.get()))
                    || crate::compat::cpp_try!(self.statement_may_throw(loop_.body.get().must()))
            }
            StmtKind::RangeFor => {
                let loop_ = stmt.cast::<RangeForStmt>().get();
                let facts = loop_.facts.get().must();
                (if let Some(range) = facts.range.get() {
                    crate::compat::cpp_try!(self.declarator_may_throw(range))
                } else {
                    false
                }) || crate::compat::cpp_try!(self.declarator_may_throw(facts.begin.get().must()))
                    || (if let Some(end) = facts.end.get() {
                        crate::compat::cpp_try!(self.declarator_may_throw(end))
                    } else {
                        false
                    })
                    || crate::compat::cpp_try!(self.may_throw(facts.condition.node()))
                    || crate::compat::cpp_try!(self.may_throw(facts.increment.node()))
                    || crate::compat::cpp_try!(self.declarator_may_throw(&facts.declaration))
                    || crate::compat::cpp_try!(self.statement_may_throw(loop_.body.get().must()))
            }
            StmtKind::Return => {
                crate::compat::cpp_try!(self.may_throw(stmt.cast::<ValueStmt>().get().value.get()))
            }
            StmtKind::Throw => true,
            StmtKind::Try => {
                let attempt = stmt.cast::<TryStmt>().get();
                if crate::compat::cpp_try!(
                    self.statement_may_throw(attempt.body.get().must().upcast())
                ) {
                    return Ok(true);
                }
                for handler in attempt.handlers.iter() {
                    if crate::compat::cpp_try!(
                        self.statement_may_throw(handler.body.get().must().upcast())
                    ) {
                        return Ok(true);
                    }
                }
                false
            }
            StmtKind::Case => {
                crate::compat::cpp_try!(
                    self.statement_may_throw(stmt.cast::<CaseStmt>().get().body.get().must())
                )
            }
            StmtKind::Default | StmtKind::Labeled => {
                crate::compat::cpp_try!(
                    self.statement_may_throw(stmt.cast::<LabeledStmt>().get().body.get().must())
                )
            }
            StmtKind::Asm => {
                let assembly = stmt.cast::<AsmStmt>().get();
                for operands in [&assembly.outputs, &assembly.inputs] {
                    for operand in operands.iter() {
                        if crate::compat::cpp_try!(self.may_throw(operand.expression.get())) {
                            return Ok(true);
                        }
                    }
                }
                false
            }
            _ => false,
        })
    }
}
pub(super) fn MemberTemplateSpecialization(
    cls: Option<&super::super::entity_records_h::ClassEntity>,
) -> bool {
    let Some(facts) = cls.and_then(|cls| cls.templ.get()) else {
        return false;
    };
    facts.role.get() == super::super::template_records_h::TemplateRole::Specialization
        && facts
            .pattern
            .get()
            .and_then(|pattern| pattern.base.owner.get())
            .is_some_and(|owner| owner.kind == super::super::semantic_graph_h::ScopeKind::Class)
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn caller_destroyed(
        &self,
        parameter: Option<&'u SemanticType>,
    ) -> Result<bool, EmissionFailure> {
        let Some(parameter) = parameter else {
            return Ok(false);
        };
        if parameter.is_reference() {
            return Ok(false);
        }
        let Some(cls) = ClassOfRef(parameter) else {
            return Ok(false);
        };
        Ok(
            !crate::compat::cpp_try!(self.lowering_.passed_directly(cls))
                && Self::needs_destruction(parameter),
        )
    }
    pub fn caller_destroys_type(
        &self,
        function: Option<&'u SemanticType>,
    ) -> Result<bool, EmissionFailure> {
        let Some(function) = function else {
            return Ok(false);
        };
        if function.kind != SemanticKind::Function || function.param_count() == 0 {
            return Ok(false);
        }
        let key = std::ptr::from_ref(function).cast();
        let known = self.lowering_.caller_destroyed_types_.find(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let mut destroys = false;
        for &param in function.param_list() {
            if crate::compat::cpp_try!(self.caller_destroyed(Some(param))) {
                destroys = true;
                break;
            }
        }
        crate::compat::cpp_try!(
            self.lowering_
                .caller_destroyed_types_
                .set(key, u32::from(destroys))
        );
        Ok(destroys)
    }
    pub fn caller_destroys(
        &self,
        function: Option<&'u FunctionEntity>,
    ) -> Result<bool, EmissionFailure> {
        let Some(function) = function else {
            return Ok(false);
        };
        self.caller_destroys_type(Some(function.base.r#type.get().must().canonical_type()))
    }
    pub fn invokes_caller_destroyed(
        &self,
        e: Node<'u, Expr>,
        facts: &'u ExprFacts,
    ) -> Result<bool, EmissionFailure> {
        let invoked = facts.entity.get_as::<FunctionEntity>();
        if let Some(conversion) = facts.conversion.borrow()
            && crate::compat::cpp_try!(self.caller_destroys(conversion.constructor.borrow()))
        {
            return Ok(true);
        }
        match e.kind {
            ExprKind::Call => {
                if invoked.is_some() {
                    return self.caller_destroys(invoked);
                }
                let callee = WithoutParentheses(e.cast::<CallExpr>().get().callee.node().must());
                let mut ty = callee
                    .get()
                    .facts
                    .get()
                    .and_then(|facts| facts.r#type.get());
                if let Some(t) = ty
                    && (t.kind == SemanticKind::Pointer
                        || t.kind == SemanticKind::MemberPointer
                        || t.is_reference())
                {
                    ty = t.element_type();
                }
                Ok(if let Some(ty) = ty {
                    crate::compat::cpp_try!(self.caller_destroys_type(Some(ty.canonical_type())))
                } else {
                    false
                })
            }
            ExprKind::FunctionalCast | ExprKind::BracedInit => self.caller_destroys(invoked),
            ExprKind::New => self.caller_destroys(e.cast::<NewExpr>().get().constructor.get()),
            ExprKind::Binary
            | ExprKind::Assign
            | ExprKind::Unary
            | ExprKind::Postfix
            | ExprKind::Subscript => Ok(facts.flags() & kOperatorCall != 0
                && crate::compat::cpp_try!(self.caller_destroys(invoked))),
            _ => Ok(false),
        }
    }
    pub fn scan_default_temporaries(
        &self,
        function: Option<&'u FunctionEntity>,
        written: u32,
    ) -> Result<(), EmissionFailure> {
        let Some(function) = function else {
            return Ok(());
        };
        let Some(defaults) = function.default_arguments_slice() else {
            return Ok(());
        };
        let params = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list();
        for i in written..params.len() as u32 {
            if defaults[i as usize].is_null() {
                continue;
            }
            let argument = crate::compat::cpp_try!(self.lowering_.default_argument(function, i));
            crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(argument)));
            let parameter = params[i as usize];
            if !parameter.is_reference() && ClassOfRef(parameter).is_some() {
                crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::ParameterMarker));
            }
        }
        Ok(())
    }
    pub fn scan_constructor_temporaries(
        &self,
        expr: Node<'u, Expr>,
    ) -> Result<(), EmissionFailure> {
        let facts = expr.get().facts.get().must();
        let Some(constructor) = facts.entity.get_as::<FunctionEntity>() else {
            return Ok(());
        };
        if !constructor.constructor.get() || constructor.default_arguments.is_null() {
            return Ok(());
        }
        let mut list: Option<Node<'u, BracedInitList>> = None;
        let mut written = 1;
        if expr.kind == ExprKind::FunctionalCast {
            let cast = expr.cast::<FunctionalCastExpr>().get();
            if !cast.braced.is_null() {
                return Ok(());
            }
            written = cast.arguments.len();
        } else if expr.kind == ExprKind::BracedInit {
            list = Some(expr.cast::<BracedInitList>());
        } else if expr.kind != ExprKind::Cast {
            return Ok(());
        }
        if let Some(list) = list {
            let list = list.get();
            written = if list.base_.facts.get().must().flags() & kInitializerList != 0 {
                1
            } else {
                list.elements.len()
            };
        }
        self.scan_default_temporaries(Some(constructor), written)
    }
    #[inline(never)]
    pub fn creates_temporaries(
        &self,
        root: Option<Node<'u, Expr>>,
        mut calls: Option<&mut CallTemporaries>,
        reachable: bool,
        object: Option<&'u SemanticType>,
    ) -> Result<bool, EmissionFailure> {
        if self.lowering_.unit_graph().nontrivial_destructors.get() == 0 {
            return Ok(false);
        }
        let Some(root_node) = root else {
            return Ok(false);
        };
        let top = WithoutParentheses(root_node);
        let base = self.throw_scan_.len();
        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(Some(root_node))));
        let mut found = false;
        let mut parameter = false;
        while (!found || calls.is_some()) && self.throw_scan_.len() > base {
            let expr = match self.throw_scan_.pop().must() {
                ThrowScanItem::ParameterMarker => {
                    parameter = true;
                    continue;
                }
                ThrowScanItem::Expr(expr) => expr,
            };
            let counted = !parameter;
            parameter = false;
            let Some(expr) = expr else {
                continue;
            };
            let mut e = WithoutParentheses(expr);
            let Some(mut facts) = e.get().facts.get() else {
                continue;
            };
            if facts.flags() & kFolded != 0 {
                continue;
            }
            if facts.flags() & kImmediateValue == 0 {
                crate::compat::cpp_try!(self.scan_constructor_temporaries(e));
            }
            let mut c = facts.conversion.borrow();
            while let Some(conv) = c {
                crate::compat::cpp_try!(
                    self.scan_default_temporaries(conv.constructor.borrow(), 1)
                );
                c = conv.after.borrow();
            }
            if crate::compat::cpp_try!(self.invokes_caller_destroyed(e, facts)) {
                found = true;
                if calls.is_none() {
                    break;
                }
            }
            if facts.flags() & (kUserConverted | kImmediateValue) == kUserConverted {
                facts = facts.original().must();
                if e.kind == ExprKind::Binary
                    && facts.flags() & (kRewrittenComparison | kUserConverted | kImmediateValue)
                        == kRewrittenComparison
                {
                    e = facts.replacement().must();
                    facts = e.get().facts.get().must();
                }
            }
            let own = object.is_some() && std::ptr::eq(expr.as_ptr(), root_node.as_ptr());
            let ty = facts.r#type.get();
            let destroyed = counted
                && ty.is_some_and(|ty| {
                    facts.category() == ValueCategory::PRValue
                        && !ty.is_reference()
                        && (ty.unqualified_type().kind == SemanticKind::Class
                            || (ty.kind == SemanticKind::Array
                                && (e.kind == ExprKind::FunctionalCast
                                    || e.kind == ExprKind::BracedInit)))
                        && Self::needs_destruction(ty)
                        && !(own && ClassOf(ty) == ClassOf(object.must()))
                });
            if calls.is_none()
                && facts.flags() & kInitializerList != 0
                && facts
                    .target()
                    .is_some_and(|target| Self::needs_destruction(target) && target.bound != 0)
            {
                found = true;
                break;
            }
            if destroyed && calls.is_none() {
                found = true;
                break;
            }
            if destroyed
                && Self::CallResult(e, facts)
                && let Some(calls) = calls.as_deref_mut()
                && (!std::ptr::eq(e.as_ptr(), top.as_ptr()) || calls.root)
            {
                let ty = ty.must();
                found = true;
                calls.member_template =
                    calls.member_template || MemberTemplateSpecialization(ClassOfRef(ty));
                calls.throwing_destructor = calls.throwing_destructor
                    || crate::compat::cpp_try!(self.destructor_may_throw(ty));
            }
            if calls.is_none()
                && counted
                && !own
                && let Some(conv) = facts.conversion.borrow()
                && conv.constructor.borrow().is_some()
                && let Some(result) = conv.result.borrow()
                && Self::needs_destruction(result)
            {
                found = true;
                break;
            }
            if calls.is_none()
                && counted
                && let Some(conv) = facts.conversion.borrow()
                && let Some(after) = conv.after.borrow()
                && after.constructor.borrow().is_some()
                && Self::needs_destruction(
                    conv.constructor
                        .borrow()
                        .must()
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type()
                        .must(),
                )
            {
                found = true;
                break;
            }
            if facts.flags() & kImmediateValue != 0 {
                continue;
            }
            match e.kind {
                ExprKind::Coroutine => {
                    crate::compat::cpp_try!(CoroutineEvaluations(
                        e.cast(),
                        Some(facts),
                        &self.throw_scan_,
                    ));
                }
                ExprKind::Binary | ExprKind::Assign => {
                    let binary = e.cast::<BinaryExpr>().get();
                    let function = if facts.flags() & kOperatorCall != 0 {
                        facts.entity.get_as::<FunctionEntity>()
                    } else {
                        None
                    };
                    let member = function
                        .is_some_and(|function| function.member.get() && !function.is_static.get());
                    let operands = [binary.right.get(), binary.left.get()];
                    let params = function.map(|function| {
                        function
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_list()
                    });
                    for (k, operand) in operands.into_iter().enumerate() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(operand))
                        );
                        let index = (if k == 0 { 1i32 } else { 0 }) - i32::from(member);
                        if let Some(params) = params
                            && index >= 0
                            && (index as usize) < params.len()
                        {
                            let param = params[index as usize];
                            if !param.is_reference() && ClassOfRef(param).is_some() {
                                crate::compat::cpp_try!(
                                    self.throw_scan_.push(ThrowScanItem::ParameterMarker)
                                );
                            }
                        }
                    }
                }
                ExprKind::Conditional => {
                    let choice = e.cast::<ConditionalExpr>();
                    let choice_ref = choice.get();
                    let pruned = reachable
                        && std::ptr::eq(e.as_ptr(), top.as_ptr())
                        && facts.category() == ValueCategory::PRValue
                        && ClassOfRef(facts.r#type.get().must()).is_none();
                    let else_expr = choice_ref.else_expr.get();
                    if !pruned
                        || !else_expr
                            .is_some_and(|operand| Self::unreachable_operand(choice, operand))
                    {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(else_expr))
                        );
                    }
                    if let Some(then_expr) = choice_ref.then_expr.get()
                        && (!pruned || !Self::unreachable_operand(choice, then_expr))
                    {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(Some(then_expr)))
                        );
                    }
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice_ref.condition.get()))
                    );
                }
                ExprKind::Unary | ExprKind::Postfix => {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<UnaryExpr>().get().operand.get()
                    )))
                }
                ExprKind::Call => {
                    let call = e.cast::<CallExpr>().get();
                    let called = WithoutParentheses(call.callee.node().must());
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        if called.kind == ExprKind::Member {
                            called.cast::<MemberExpr>().get().base.node()
                        } else {
                            Some(called)
                        },
                    )));
                    let callee = if facts.flags() & kDirectCall != 0 {
                        facts.entity.get_as::<FunctionEntity>()
                    } else {
                        None
                    };
                    let params = callee.map(|callee| {
                        callee
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_list()
                    });
                    let args = call.arguments.as_nodes();
                    if self.record_clean_.get() && !args.is_empty() {
                        let mut whole = true;
                        if let Some(params) = params {
                            for &param in params.iter().take(args.len()) {
                                whole =
                                    whole && (param.is_reference() || ClassOfRef(param).is_none());
                            }
                        }
                        if whole {
                            crate::compat::cpp_try!(self.clean_scratch_.push(args[0].must()));
                        }
                    }
                    crate::compat::cpp_try!(
                        self.scan_default_temporaries(callee, args.len() as u32)
                    );
                    for (i, &argument) in args.iter().enumerate() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(argument))
                        );
                        if let Some(params) = params
                            && i < params.len()
                        {
                            let param = params[i];
                            if !param.is_reference() && ClassOfRef(param).is_some() {
                                crate::compat::cpp_try!(
                                    self.throw_scan_.push(ThrowScanItem::ParameterMarker)
                                );
                            }
                        }
                    }
                }
                ExprKind::FunctionalCast => {
                    let cast = e.cast::<FunctionalCastExpr>().get();
                    let args = cast.arguments.as_nodes();
                    if self.record_clean_.get() && !args.is_empty() {
                        crate::compat::cpp_try!(self.clean_scratch_.push(args[0].must()));
                    }
                    for &argument in args {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(argument))
                        );
                    }
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(cast.braced.get().map(Node::upcast)))
                    );
                }
                ExprKind::Subscript => {
                    let subscript = e.cast::<SubscriptExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(subscript.index.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(subscript.base.get()))
                    );
                }
                ExprKind::Member => crate::compat::cpp_try!(self.throw_scan_.push(
                    ThrowScanItem::Expr(e.cast::<MemberExpr>().get().base.node())
                )),
                ExprKind::TypeTrait => {
                    if facts.flags() & kDynamicType != 0 {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                            e.cast::<TypeTraitExpr>().get().operand.get()
                        )));
                    }
                }
                ExprKind::Cast => crate::compat::cpp_try!(self.throw_scan_.push(
                    ThrowScanItem::Expr(e.cast::<CastExpr>().get().operand.get())
                )),
                ExprKind::BracedInit => {
                    for &element in e.cast::<BracedInitList>().get().elements.as_nodes() {
                        crate::compat::cpp_try!(
                            self.throw_scan_.push(ThrowScanItem::Expr(element))
                        );
                    }
                }
                ExprKind::Delete => crate::compat::cpp_try!(self.throw_scan_.push(
                    ThrowScanItem::Expr(e.cast::<DeleteExpr>().get().operand.get())
                )),
                ExprKind::New => {
                    crate::compat::cpp_try!(self.scan_allocation_temporaries(e, facts));
                }
                _ => {}
            }
        }
        self.throw_scan_.truncate(base);
        Ok(found)
    }

    fn scan_allocation_temporaries(
        &self,
        e: Node<'u, Expr>,
        facts: &'u crate::expression_facts_h::ExprFacts,
    ) -> Result<(), EmissionFailure> {
        let allocation = e.cast::<NewExpr>().get();
        let placement = allocation.placement.as_nodes();
        for &argument in placement {
            crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(argument)));
        }
        let first =
            (placement.len() as u32).wrapping_add(if allocation.implicit_alignment.get() != 0 {
                2
            } else {
                1
            });
        crate::compat::cpp_try!(
            self.scan_default_temporaries(facts.entity.get_as::<FunctionEntity>(), first)
        );
        crate::compat::cpp_try!(
            self.throw_scan_
                .push(ThrowScanItem::Expr(allocation.count.node()))
        );
        if let Some(init) = allocation.initializer.get() {
            let init = init.get();
            if init.kind == InitializerKind::Parenthesized {
                for &argument in init.arguments.as_nodes() {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(argument)));
                }
            } else {
                crate::compat::cpp_try!(
                    self.throw_scan_
                        .push(ThrowScanItem::Expr(init.expression.get()))
                );
            }
        }

        Ok(())
    }
    #[inline(never)]
    pub fn note_call_arguments(
        &self,
        function: Option<&'u FunctionEntity>,
        written: &[Option<Node<'u, Expr>>],
    ) -> Result<(), EmissionFailure> {
        if !self.hidden_eh_.get() || !self.eager_pending_.get() || self.region_open_.get() {
            return Ok(());
        }
        if written.is_empty()
            || self
                .clean_arguments_
                .find(written[0].map_or(std::ptr::null(), |expr| expr.as_ptr().cast()))
                == PointerMap::kMissing
        {
            self.record_clean_.set(true);
            self.clean_scratch_.clear();
            let mut made = false;
            for &argument in written {
                if crate::compat::cpp_try!(self.creates_temporaries(argument, None, false, None)) {
                    made = true;
                    break;
                }
            }
            self.record_clean_.set(false);
            if made {
                self.eager_call_.set(true);
                return Ok(());
            }
            for i in 0..self.clean_scratch_.len() {
                crate::compat::cpp_try!(
                    self.clean_arguments_
                        .set(self.clean_scratch_.at(i).as_ptr().cast(), 1)
                );
            }
        }
        let Some(function) = function else {
            return Ok(());
        };
        let Some(defaults) = function.default_arguments_slice() else {
            return Ok(());
        };
        let param_count = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count();
        let mut i = written.len() as u32;
        while i < param_count {
            if !defaults[i as usize].is_null() {
                let argument =
                    crate::compat::cpp_try!(self.lowering_.default_argument(function, i));
                if crate::compat::cpp_try!(self.creates_temporaries(argument, None, false, None)) {
                    self.eager_call_.set(true);
                    return Ok(());
                }
            }
            i += 1;
        }
        Ok(())
    }
    #[inline(never)]
    pub fn element_temporaries(
        &self,
        constructor: Option<&'u FunctionEntity>,
        throws: Option<&mut bool>,
    ) -> Result<bool, EmissionFailure> {
        let Some(constructor) = constructor else {
            if let Some(throws) = throws {
                *throws = crate::compat::cpp_try!(self.call_may_throw(None));
            }
            return Ok(false);
        };
        if constructor.trivial.get() {
            if let Some(throws) = throws {
                *throws = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
            }
            return Ok(false);
        }
        let key = std::ptr::from_ref(constructor)
            .cast::<u8>()
            .wrapping_add(usize::from(self.hidden_eh_.get()))
            .cast();
        let mut known = self.lowering_.element_temporaries_.find(key);
        if known == PointerMap::kMissing {
            let mut made = crate::compat::cpp_try!(self.caller_destroys(Some(constructor)));
            let mut raises = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
            let ty = constructor.base.r#type.get().must().canonical_type();
            if let Some(defaults) = constructor.default_arguments_slice() {
                let mut i = 0;
                while i < ty.param_count() {
                    let argument = if !defaults[i as usize].is_null() {
                        crate::compat::cpp_try!(self.lowering_.default_argument(constructor, i))
                    } else {
                        None
                    };
                    if argument.is_some() {
                        made = made
                            || crate::compat::cpp_try!(
                                self.creates_temporaries(argument, None, false, None)
                            );
                        raises = raises || crate::compat::cpp_try!(self.may_throw(argument));
                    }
                    i += 1;
                }
            }
            known = u32::from(made) | (u32::from(raises) << 1);
            crate::compat::cpp_try!(self.lowering_.element_temporaries_.set(key, known));
        }
        if let Some(throws) = throws {
            *throws = known & 2 != 0;
        }
        Ok(known & 1 != 0)
    }
    pub fn branched_regions(&self, root: Option<Node<'u, Expr>>) -> Result<bool, EmissionFailure> {
        let base = self.throw_scan_.len();
        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(root)));
        let mut found = false;
        let mut marked = false;
        let push = |operand: Option<Node<'u, Expr>>,
                    evaluated_conditionally: bool|
         -> Result<(), crate::compat::BadAlloc> {
            crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(operand)));
            if evaluated_conditionally {
                crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::ParameterMarker));
            }
            Ok(())
        };
        while !found && self.throw_scan_.len() > base {
            let expr = match self.throw_scan_.pop().must() {
                ThrowScanItem::ParameterMarker => {
                    marked = true;
                    continue;
                }
                ThrowScanItem::Expr(expr) => expr,
            };
            let branched = marked;
            marked = false;
            let Some(expr) = expr else {
                continue;
            };
            let e = WithoutParentheses(expr);
            let facts = e.get().facts.get();
            if facts.is_some_and(|facts| facts.flags() & kFolded != 0) {
                continue;
            }
            match e.kind {
                ExprKind::Statement => found = branched,
                ExprKind::Coroutine => {
                    found = e
                        .cast::<super::super::ast_expressions_h::CoroutineExpr>()
                        .operation
                        != TokenKind::KW_CO_RETURN;
                }
                ExprKind::Throw => crate::compat::cpp_try!(push(
                    e.cast::<super::super::ast_expressions_h::ThrowExpr>()
                        .get()
                        .operand
                        .get(),
                    branched,
                )),
                ExprKind::Binary | ExprKind::Assign => {
                    let binary = e.cast::<BinaryExpr>().get();
                    let logical = (binary.op == TokenKind::OP_LAND
                        || binary.op == TokenKind::OP_LOR)
                        && facts.is_none_or(|facts| facts.flags() & kOperatorCall == 0);
                    crate::compat::cpp_try!(push(binary.right.get(), branched || logical));
                    crate::compat::cpp_try!(push(binary.left.get(), branched));
                }
                ExprKind::Conditional => {
                    found = true;
                    let choice = e.cast::<ConditionalExpr>().get();
                    crate::compat::cpp_try!(push(choice.else_expr.get(), true));
                    crate::compat::cpp_try!(push(choice.then_expr.get(), true));
                    crate::compat::cpp_try!(push(choice.condition.get(), branched));
                }
                ExprKind::Unary | ExprKind::Postfix => crate::compat::cpp_try!(push(
                    e.cast::<UnaryExpr>().get().operand.get(),
                    branched,
                )),
                ExprKind::Call => {
                    let call = e.cast::<CallExpr>().get();
                    let callee = WithoutParentheses(call.callee.node().must());
                    crate::compat::cpp_try!(push(
                        if callee.kind == ExprKind::Member {
                            callee.cast::<MemberExpr>().get().base.node()
                        } else {
                            Some(callee)
                        },
                        branched,
                    ));
                    for &argument in call.arguments.as_nodes() {
                        crate::compat::cpp_try!(push(argument, branched));
                    }
                    let function = facts
                        .filter(|facts| facts.flags() & kDirectCall != 0)
                        .and_then(|facts| facts.entity.get_as::<FunctionEntity>());
                    if let Some(function) = function
                        && !function.default_arguments.is_null()
                    {
                        for i in call.arguments.len()
                            ..function
                                .base
                                .r#type
                                .get()
                                .must()
                                .canonical_type()
                                .param_count()
                        {
                            let argument = crate::compat::cpp_try!(
                                self.lowering_.default_argument(function, i)
                            );
                            crate::compat::cpp_try!(push(argument, branched));
                        }
                    }
                }
                ExprKind::FunctionalCast => {
                    let cast = e.cast::<FunctionalCastExpr>().get();
                    for &argument in cast.arguments.as_nodes() {
                        crate::compat::cpp_try!(push(argument, branched));
                    }
                    crate::compat::cpp_try!(push(cast.braced.get().map(Node::upcast), branched));
                }
                ExprKind::Subscript => {
                    let sub = e.cast::<SubscriptExpr>().get();
                    crate::compat::cpp_try!(push(sub.index.get(), branched));
                    crate::compat::cpp_try!(push(sub.base.get(), branched));
                }
                ExprKind::Member => {
                    crate::compat::cpp_try!(push(
                        e.cast::<MemberExpr>().get().base.node(),
                        branched,
                    ))
                }
                ExprKind::Cast => {
                    crate::compat::cpp_try!(push(
                        e.cast::<CastExpr>().get().operand.get(),
                        branched,
                    ))
                }
                ExprKind::BracedInit => {
                    for &element in e.cast::<BracedInitList>().get().elements.as_nodes() {
                        crate::compat::cpp_try!(push(element, branched));
                    }
                }
                ExprKind::Delete => {
                    let entity = facts.and_then(|facts| ClassOfRef(facts.target().must()));
                    if let Some(entity) = entity
                        && let Some(destructor) = entity.destructor.get()
                        && !destructor.trivial.get()
                    {
                        found = crate::compat::cpp_try!(self.call_may_throw(Some(destructor)));
                    }
                    crate::compat::cpp_try!(push(
                        e.cast::<DeleteExpr>().get().operand.get(),
                        branched,
                    ));
                }
                ExprKind::New => {
                    let allocation = e.cast::<NewExpr>();
                    let alloc_ref = allocation.get();
                    found = branched
                        || (facts.is_some()
                            && crate::compat::cpp_try!(self.tests_allocation(allocation)));
                    for &argument in alloc_ref.placement.as_nodes() {
                        crate::compat::cpp_try!(push(argument, branched));
                    }
                    crate::compat::cpp_try!(push(alloc_ref.count.node(), branched));
                    if let Some(init) = alloc_ref.initializer.get() {
                        let init = init.get();
                        if init.kind == InitializerKind::Parenthesized {
                            for &argument in init.arguments.as_nodes() {
                                crate::compat::cpp_try!(push(argument, branched));
                            }
                        } else {
                            crate::compat::cpp_try!(push(init.expression.get(), branched));
                        }
                    }
                }
                _ => {}
            }
        }
        self.throw_scan_.truncate(base);
        Ok(found)
    }
    pub fn definition_may_throw(&self) -> Result<bool, EmissionFailure> {
        if !self.lowering_.exceptions() {
            return Ok(false);
        }
        self.definition_statements_may_throw()
    }
    pub fn definition_statements_may_throw(&self) -> Result<bool, EmissionFailure> {
        use super::super::function_records_h::CopyKind;
        let function = self.function().must();
        let assignment = (function.implicit.get() || function.synthesized.get())
            && (function.copy_kind.get() == CopyKind::CopyAssignment
                || function.copy_kind.get() == CopyKind::MoveAssignment);
        if (function.constructor.get() || assignment)
            && crate::compat::cpp_try!(self.plan_may_throw(function.init_slice()))
        {
            return Ok(true);
        }
        if let Some(written) = function.delegation.get() {
            if crate::compat::cpp_try!(self.call_may_throw(function.delegate.get()))
                || if let Some(list) = written.list.get() {
                    crate::compat::cpp_try!(self.may_throw(Some(list.upcast())))
                } else {
                    false
                }
            {
                return Ok(true);
            }
            for &argument in written.arguments.as_nodes() {
                if crate::compat::cpp_try!(self.may_throw(argument)) {
                    return Ok(true);
                }
            }
        }
        if function.destructor.get() {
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
            let mut member = if entity.key.get() == TokenKind::KW_UNION {
                None
            } else {
                entity.members.get()
            };
            while let Some(current) = member {
                let ty = current.variable.get().must().r#type.get().must();
                if Self::needs_destruction(ty)
                    && crate::compat::cpp_try!(
                        self.call_may_throw(Self::object_class(ty).must().destructor.get())
                    )
                {
                    return Ok(true);
                }
                member = current.next.get();
            }
            let mut base = entity.bases.get();
            while let Some(current) = base {
                let cls = current.class();
                if Self::needs_destruction(cls.base.r#type.get().must())
                    && crate::compat::cpp_try!(self.call_may_throw(cls.destructor.get()))
                {
                    return Ok(true);
                }
                base = current.next.get();
            }
        }
        let body = function.body.borrow();
        Ok(
            if let Some(body) = body
                && super::super::function_records_h::UsesFunctionBody(function)
            {
                crate::compat::cpp_try!(self.statement_may_throw(body.body.get().must().upcast()))
            } else {
                false
            },
        )
    }
    pub fn plan_may_throw(
        &self,
        inits: &'u [super::super::function_records_h::SubobjectInit],
    ) -> Result<bool, EmissionFailure> {
        for init in inits {
            if init.inner_count() != 0
                && crate::compat::cpp_try!(self.plan_may_throw(init.inner_slice()))
            {
                return Ok(true);
            }
            let written = init.mem_initializer.get();
            let constructor = init.constructor.get();
            let runs = written.is_some()
                || !init.default_initializer.is_null()
                || constructor.is_some_and(|c| !c.trivial.get())
                || init.forwards();
            if runs && crate::compat::cpp_try!(self.call_may_throw(constructor)) {
                return Ok(true);
            }
            if runs
                && let Some(constructor) = constructor
                && !constructor.constructor.get()
            {
                let returned = constructor
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .element_type()
                    .must();
                if !returned.is_reference()
                    && Self::destroyed_temporary(returned)
                    && crate::compat::cpp_try!(self.destructor_may_throw(returned))
                {
                    return Ok(true);
                }
            }
            if let Some(written) = written {
                for &argument in written.arguments.as_nodes() {
                    if crate::compat::cpp_try!(self.may_throw(argument)) {
                        return Ok(true);
                    }
                }
                if let Some(list) = written.list.get()
                    && crate::compat::cpp_try!(self.may_throw(Some(list.upcast())))
                {
                    return Ok(true);
                }
            }
            if crate::compat::cpp_try!(
                self.initializer_may_throw(init.default_initializer.ref_node())
            ) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    #[inline(never)]
    pub fn open_region(&self, empty: bool, mut here: bool) -> Result<(), EmissionFailure> {
        if !self.lowering_.exceptions() {
            return Ok(());
        }
        let boundary = self.segment_temporaries_.get()
            && self.full_expression_.get()
            && self.eh_contexts_.len()
                > if self.innermost_try_.get() != usize::MAX {
                    self.innermost_try_.get() + 1
                } else {
                    0
                };
        if self.region_open_.get()
            || (self.chain_empty() && !empty && !boundary && !self.tracked_.get().active)
            || self.static_initializer_.get()
            || self.explicit_regions_.get() != 0
        {
            return Ok(());
        }
        if self.result_here_.get() {
            here = true;
            self.eager_pending_.set(false);
            self.result_here_.set(false);
        }
        let entry = if self.tracked_region() {
            crate::compat::cpp_try!(self.tracked_target())
        } else if self.eh_contexts_.is_empty() {
            crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len()))
        } else {
            crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
        };
        let mut inst = make_instruction(Opcode::EhTry, Type::scalar(TypeKind::Void));
        inst.ops[0] = Value::block(entry);
        if !self.eager_pending_.get() && self.split_block_.get() == self.builder_.insertion_block()
        {
            here = true;
        }
        let mut mark = None;
        if self.tracked_region() && !here {
            mark = self.earliest_mark();
        } else if self.eager_pending_.get() && !empty {
            let mut i = 0;
            while i < self.call_marks_.len() {
                let pending = self.call_marks_.at(i);
                if pending.block == self.segment_block_.get() {
                    mark = Some(pending);
                    break;
                }
                i += 1;
            }
        }
        let insertion = if let Some(mark) = mark {
            Some((mark.block, mark.after))
        } else if self.eager_pending_.get() && !self.tracked_region() {
            Some((self.segment_block_.get(), self.segment_after_.get()))
        } else if !here
            && !self.tracked_region()
            && self.full_expression_.get()
            && !self.terminated_.get()
            && let Some(mark) = self.call_marks_.last()
            && mark.block == self.builder_.insertion_block()
            && mark.depth == self.cleanups_.len()
        {
            Some((mark.block, mark.after))
        } else if !here
            && self.construction_.get()
            && !self.full_expression_.get()
            && !self.region_segment_.get()
            && self.construction_block_.get() != self.builder_.insertion_block()
            && self.construction_depth_.get() == self.cleanups_.len()
        {
            Some((
                self.construction_block_.get(),
                self.construction_after_.get(),
            ))
        } else {
            None
        };
        let marker = if let Some((block, after)) = insertion {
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
            crate::compat::cpp_try!(self.builder_.insert_after(block, after, inst))
        } else {
            crate::compat::cpp_try!(self.emit(&inst))
        };
        crate::compat::cpp_try!(self.note_region(marker));
        self.region_depth_.set(self.cleanups_.len());
        self.region_entry_.set(entry);
        let mut i = self.aggregate_members_.get();
        while self.aggregate_members_.get() != usize::MAX
            && i < self.cleanups_.len()
            && !self.member_landing_.get()
        {
            self.member_landing_.set(self.cleanups_.at(i).member);
            i += 1;
        }
        self.eager_pending_.set(false);
        self.deferred_region_.set(false);
        self.region_open_.set(true);
        self.regions_opened_
            .set(self.regions_opened_.get().wrapping_add(1));
        self.open_serial_.set(self.regions_opened_.get());
        Ok(())
    }
}
