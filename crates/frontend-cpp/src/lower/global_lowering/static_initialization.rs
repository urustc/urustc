use super::*;
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn static_lvalue(
        &self,
        expr: Node<'u, Expr>,
        out: &mut StaticValue<'u>,
    ) -> Result<bool, SymbolFailure> {
        out.root = None;
        out.stride = 0;
        let expression = WithoutParentheses(expr);
        let Some(facts) = expression.get().facts.get() else {
            return Ok(false);
        };
        if let Some(literal) = expression.downcast::<FunctionalCastExpr>()
            && !literal.compound_type.is_null()
            && literal.compound_static.get()
        {
            out.kind = StaticValueKind::Address;
            out.symbol = crate::compat::cpp_try!(self.compound_literal(literal));
            out.offset = 0;
            return Ok(true);
        }
        match expression.kind {
            ExprKind::Id => {
                let Some(entity) = facts.entity.handle() else {
                    return Ok(false);
                };
                if let Some(function) = entity.downcast::<FunctionEntity>() {
                    crate::compat::cpp_try!(self.demand(function.get(), EntryVariant::Complete,));
                    out.symbol = crate::compat::cpp_try!(self.function_symbol(function.get(),));
                    out.offset = 0;
                    return Ok(true);
                }
                let Some(variable_ref) = entity.downcast::<VariableEntity>() else {
                    return Ok(false);
                };
                let variable = variable_ref.get();
                if variable.is_static.get()
                    && !variable.is_thread_local().get()
                    && !variable.base.r#type.get().must().is_reference()
                    && variable
                        .base
                        .owner
                        .get()
                        .is_some_and(|o| matches!(o.kind, ScopeKind::Block | ScopeKind::Function))
                {
                    let local = self
                        .local_static_index_
                        .find(ptr::from_ref(variable).cast());
                    if local == PointerMap::kMissing {
                        return Ok(false);
                    }
                    out.symbol = self.local_statics_.at(local as usize).symbol;
                    out.offset = 0;
                    return Ok(true);
                }
                if variable.member.get()
                    || variable
                        .base
                        .owner
                        .get()
                        .is_none_or(|o| o.kind != ScopeKind::Namespace)
                    || variable.is_thread_local().get()
                {
                    return Ok(false);
                }
                if variable.base.r#type.get().must().is_reference() {
                    let index = self.reference_index_.find(ptr::from_ref(variable).cast());
                    if index == PointerMap::kMissing {
                        return Ok(false);
                    }
                    let target = self.reference_targets_.at(index as usize);
                    out.symbol = target.symbol;
                    out.offset = target.offset;
                    out.root = target.root;
                    out.stride = target.stride;
                    return Ok(true);
                }
                out.symbol = crate::compat::cpp_try!(self.variable_symbol(variable));
                out.offset = 0;
                {
                    let var_type = variable.base.r#type.get().must().canonical_type();
                    let mut element = var_type;
                    while let Some(inner) = element.array_element() {
                        element = inner.canonical_type();
                    }
                    out.root = ClassOfRef(element.unqualified_type());
                    if out.root.is_some() && var_type.kind == SemanticKind::Array {
                        out.stride =
                            crate::compat::cpp_try!(self.size_of(element, expression.location,));
                    }
                }
                Ok(true)
            }
            ExprKind::Literal => {
                // A literal operator's array result is obtained by its call.
                if facts.r#type.get().must().kind != SemanticKind::Array
                    || facts.flags() & kUserLiteral != 0
                {
                    return Ok(false);
                }
                out.symbol = crate::compat::cpp_try!(
                    self.string_literal(expression.cast::<LiteralExpr>(), None,)
                );
                out.offset = 0;
                Ok(true)
            }
            ExprKind::Subscript => {
                let subscript = expression.cast::<super::super::ast_expressions_h::SubscriptExpr>();
                let commuted = facts.flags() & super::super::expression_facts_h::kCommuted != 0;
                let base = if commuted {
                    subscript.get().index.get().must()
                } else {
                    subscript.get().base.get().must()
                };
                let index = if commuted {
                    subscript.get().base.get().must()
                } else {
                    subscript.get().index.get().must()
                };
                let mut pointer: StaticValue<'u> = crate::compat::zeroed::zeroed();
                let mut count = super::super::semantic_types_h::Constant::zero();
                if !crate::compat::cpp_try!(self.static_value(base, &mut pointer, false,))
                    || pointer.kind != StaticValueKind::Address
                    || !crate::compat::cpp_try!(self.analyzer().integral_constant(
                        index,
                        self.static_scope_.get(),
                        &mut count,
                    ))
                {
                    return Ok(false);
                }
                out.symbol = pointer.symbol;
                out.offset = pointer
                    .offset
                    .wrapping_add((count.bits as i64).wrapping_mul(crate::compat::cpp_try!(
                        self.size_of(facts.r#type.get().must(), expression.location,)
                    ) as i64));
                out.root = pointer.root;
                out.stride = pointer.stride;
                Ok(true)
            }
            ExprKind::Unary => {
                let unary = expression.cast::<super::super::ast_expressions_h::UnaryExpr>();
                if unary.op != TokenKind::OP_STAR {
                    return Ok(false);
                }
                let mut pointer: StaticValue<'u> = crate::compat::zeroed::zeroed();
                if !crate::compat::cpp_try!(self.static_value(
                    unary.get().operand.get().must(),
                    &mut pointer,
                    false,
                )) || pointer.kind != StaticValueKind::Address
                {
                    return Ok(false);
                }
                out.symbol = pointer.symbol;
                out.offset = pointer.offset;
                out.root = pointer.root;
                out.stride = pointer.stride;
                Ok(true)
            }
            ExprKind::Member => self.static_member_address(out, expression, facts),
            ExprKind::Cast => {
                if facts.flags() & super::super::expression_facts_h::kReferenceCast == 0 {
                    return Ok(false);
                }
                let operand = expression
                    .cast::<super::super::ast_expressions_h::CastExpr>()
                    .get()
                    .operand
                    .get()
                    .must();
                if !crate::compat::cpp_try!(self.static_lvalue(operand, out)) {
                    return Ok(false);
                }
                // The two classes are read only under a hierarchy flag, as the
                // C++ does: a reference cast between non-class types (or to
                // the same class) has neither flag and no class to name.
                let from = ClassOfRef(operand.get().facts.get().must().r#type.get().must());
                let to = ClassOfRef(facts.r#type.get().must());
                if facts.flags() & super::super::expression_facts_h::kBaseCast != 0 {
                    return self.static_base_offset(
                        from.must(),
                        to.must(),
                        out,
                        expression.location,
                        WithoutParentheses(operand).kind == ExprKind::Member,
                    );
                } else if facts.flags() & super::super::expression_facts_h::kDerivedCast != 0 {
                    out.offset = out
                        .offset
                        .wrapping_sub(crate::compat::cpp_try!(self.base_offset(
                            to.must(),
                            from.must(),
                            expression.location
                        )) as i64);
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn static_member_address(
        &self,
        out: &mut StaticValue<'u>,
        expression: Node<'u, Expr>,
        facts: &'u crate::expression_facts_h::ExprFacts,
    ) -> Result<bool, SymbolFailure> {
        let member = expression.cast::<super::super::ast_expressions_h::MemberExpr>();
        let Some(variable) = facts
            .entity
            .handle()
            .and_then(|entity| entity.downcast::<VariableEntity>())
        else {
            return Ok(false);
        };
        let variable = variable.get();
        if !variable.member.get() || variable.base.r#type.get().must().is_reference() {
            return Ok(false);
        }
        let base_expr = member.get().base.node().must();
        if member.op == TokenKind::OP_ARROW {
            let mut pointer: StaticValue<'u> = crate::compat::zeroed::zeroed();
            if !crate::compat::cpp_try!(self.static_value(base_expr, &mut pointer, false,))
                || pointer.kind != StaticValueKind::Address
            {
                return Ok(false);
            }
            *out = pointer;
        } else if !crate::compat::cpp_try!(self.static_lvalue(base_expr, out,)) {
            return Ok(false);
        }
        let mut object_type = WithoutParentheses(base_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        if member.op == TokenKind::OP_ARROW {
            object_type = if object_type.kind == SemanticKind::Array {
                object_type.element_type().must()
            } else {
                object_type.unqualified_type().element_type().must()
            };
        }
        let object_class = ClassOfRef(object_type).must();
        let mut from = object_class;
        let member_object = member.op != TokenKind::OP_ARROW
            && WithoutParentheses(base_expr).kind == ExprKind::Member;
        let naming = crate::compat::cpp_try!(self.member_naming_class(member.upcast(),));
        if let Some(naming) = naming {
            if !ptr::eq(naming, from)
                && !crate::compat::cpp_try!(self.static_base_offset(
                    from,
                    naming,
                    out,
                    expression.location,
                    member_object,
                ))
            {
                return Ok(false);
            }
            from = naming;
        }
        let mut anonymous = 0;
        let home = crate::compat::cpp_try!(self.member_home(
            variable,
            &mut anonymous,
            expression.location,
        ))
        .must();
        if !ptr::eq(home, from)
            && !crate::compat::cpp_try!(self.static_base_offset(
                from,
                home,
                out,
                expression.location,
                member_object && ptr::eq(from, object_class),
            ))
        {
            return Ok(false);
        }
        out.offset = out
            .offset
            .wrapping_add(anonymous.wrapping_add(crate::compat::cpp_try!(
                self.member_offset(variable, expression.location,)
            )) as i64);
        Ok(true)
    }
    pub fn static_construction(
        &self,
        ty: &'u SemanticType,
        constructor: Option<&'u FunctionEntity>,
        initializer: Option<RefNode<'u, Initializer>>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let entity = if ty.kind == SemanticKind::Array {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        let Some(entity) = entity else {
            return Ok(false);
        };
        if !entity.polymorphic.get() || entity.virtuals.is_null() || VirtualBaseCount(entity) != 0 {
            return Ok(false);
        }
        if initializer.is_some_and(|init| init.kind != InitializerKind::Parenthesized) {
            return Ok(false);
        }
        let mut placements = Vec::new();
        let mut cursor = 0;
        let args = initializer.map_or(&[][..], |init| init.get().arguments.as_nodes());
        if !crate::compat::cpp_try!(self.static_constructor(
            constructor,
            args,
            0,
            &mut placements,
            &mut cursor,
            0,
        )) || cursor > crate::compat::cpp_try!(self.size_of(ty, 0))
        {
            return Ok(false);
        }
        crate::compat::stable_sort::stable_sort(&mut placements, |a, b| a.offset < b.offset);
        let mut position = 0;
        for placement in &placements {
            if placement.offset < position {
                return Ok(false);
            }
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                placement.offset - position,
                out,
            ));
            crate::compat::cpp_try!(ProgramLowering::append_item(&placement.item, out));
            position = placement.offset.wrapping_add(placement.size);
        }
        crate::compat::cpp_try!(ProgramLowering::append_zero(
            crate::compat::cpp_try!(self.size_of(ty, 0)).wrapping_sub(position),
            out,
        ));
        Ok(true)
    }
    pub fn static_constructor(
        &self,
        constructor: Option<&'u FunctionEntity>,
        arguments: &[Option<Node<'u, Expr>>],
        origin: u64,
        out: &mut Vec<StaticPlacement>,
        cursor: &mut u64,
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        let Some(ctor) = constructor else {
            return Ok(false);
        };
        if depth > 64 || !ctor.delegation.is_null() {
            return Ok(false);
        }
        if !ctor.implicit.get() && !ctor.defaulted.get() {
            let Some(body) = ctor.body.borrow() else {
                return Ok(false);
            };
            if !body.try_block.is_null() || body.body.get().is_none_or(|body| !body.items.empty()) {
                return Ok(false);
            }
        }
        let signature = ctor.base.r#type.get().must().canonical_type();
        if arguments.len() as u32 > signature.param_count() || signature.variadic {
            return Ok(false);
        }
        let mut parameters = Vec::new();
        let mut binding = ctor.scope.get().and_then(|scope| scope.bindings.get());
        while let Some(record) = binding {
            if record.kind == super::super::semantic_graph_h::BindingKind::Parameter {
                crate::compat::cpp_try!(vector::push(
                    &mut parameters,
                    record.entity.ptr().cast_const(),
                ));
            }
            binding = record.next.get();
        }
        let cls = ClassOfRef(
            ctor.base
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
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));
        *cursor = 0;
        let first = out.len();
        let mut tables = false;
        for init in ctor.init_slice() {
            if init.inner_count() != 0
                || init.forwards()
                || (init.base.is_null() && init.member.get().must().bit_field.get())
            {
                return Ok(false);
            }
            if init.base.is_null() && !tables && cls.dynamic.get() {
                if !crate::compat::cpp_try!(self.static_tables(cls, origin, out, first, cursor,)) {
                    return Ok(false);
                }
                tables = true;
            }
            let ty = if let Some(base) = init.base.get() {
                base.entity().r#type.get().must()
            } else {
                init.member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
            };
            let offset = if let Some(base) = init.base.get() {
                base.offset.get()
            } else {
                let variable = init
                    .member
                    .get()
                    .must()
                    .variable
                    .get_as::<VariableEntity>()
                    .must();
                crate::compat::cpp_try!(self.member_offset(variable, 0))
            };
            if if !init.base.is_null() {
                offset != *cursor
            } else {
                offset < *cursor
            } {
                return Ok(false);
            }
            let mut end = 0;
            if !crate::compat::cpp_try!(self.static_subobject(
                init,
                (ty, ctor),
                (arguments, &parameters),
                origin.wrapping_add(offset),
                (out, &mut end),
                depth,
            )) {
                return Ok(false);
            }
            let size = crate::compat::cpp_try!(self.size_of(ty, 0));
            *cursor = offset.wrapping_add(if !init.base.is_null() {
                size
            } else {
                end.max(size)
            });
        }
        if !tables
            && cls.dynamic.get()
            && !crate::compat::cpp_try!(self.static_tables(cls, origin, out, first, cursor,))
        {
            return Ok(false);
        }
        Ok(true)
    }
    pub fn static_tables(
        &self,
        cls: &'u ClassEntity,
        origin: u64,
        out: &mut Vec<StaticPlacement>,
        first: usize,
        cursor: &mut u64,
    ) -> Result<bool, SymbolFailure> {
        let mut tables = Vec::new();
        crate::compat::cpp_try!(self.place_tables(cls, origin, &mut tables));
        if *cursor == 0 {
            crate::compat::cpp_try!(vector::insert_copy(out, &tables));
        } else {
            for table in &tables {
                let mut found = out.len();
                for (i, output_byte) in out.iter().enumerate().skip(first) {
                    if output_byte.offset == table.offset && output_byte.item.has_address() {
                        found = i;
                    }
                }
                if found == out.len() {
                    return Ok(false);
                }
                out[found].item = table.item;
            }
        }
        *cursor = (*cursor).max(8);
        Ok(true)
    }
    pub fn static_subobject(
        &self,
        init: &'u SubobjectInit,
        (ty, constructor): (&'u SemanticType, &'u FunctionEntity),
        (arguments, parameters): (&[Option<Node<'u, Expr>>], &[*const Entity]),
        at: u64,
        (out, end): (&mut Vec<StaticPlacement>, &mut u64),
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        *end = 0;
        let sub = if ty.kind == SemanticKind::Array {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        if let Some(sub) = sub {
            if init.constructor.get().is_none_or(|ctor| ctor.trivial.get()) {
                return Ok(
                    (init.base.is_null() || sub.empty.get()) && init.mem_initializer.is_null()
                );
            }
            if sub.key.get() == TokenKind::KW_UNION || VirtualBaseCount(sub) != 0 {
                return Ok(false);
            }
            let written = init.mem_initializer.get();
            if written.is_some_and(|written| written.braced || written.pack) {
                return Ok(false);
            }
            let args = written.map_or(&[][..], |init| init.arguments.as_nodes());
            return self.static_constructor(
                init.constructor.get(),
                args,
                at,
                out,
                end,
                depth.wrapping_add(1),
            );
        }
        let single = {
            let mut element = ty;
            while let Some(next) = element.array_element() {
                element = next;
            }
            if init.member.is_null()
                || ty.is_reference()
                || (!ptr::eq(element, ty)
                    && (!init.mem_initializer.is_null()
                        || !init.default_initializer.is_null()
                        || element.unqualified_type().class_entity().is_some()))
            {
                return Ok(false);
            }
            if let Some(written) = init.mem_initializer.get() {
                if written.pack {
                    return Ok(false);
                }
                let single = if written.braced {
                    written
                        .list
                        .get()
                        .filter(|list| list.elements.len() == 1)
                        .and_then(|list| list.get().elements.get(0).must().get())
                } else if written.arguments.len() == 1 {
                    written.arguments.get(0).must().get()
                } else {
                    None
                };
                if single.is_none() {
                    return Ok(written.braced
                        && written.list.get().is_some_and(|list| list.elements.empty()));
                }
                single
            } else if let Some(default) = init.default_initializer.ref_node() {
                let single = SingleInitializer(default);
                if single.is_none() {
                    return Ok(false);
                }
                single
            } else {
                None
            }
        };
        let Some(single) = single else {
            return Ok(true);
        };
        let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if !crate::compat::cpp_try!(self.static_parameter_value(
            single,
            ty,
            constructor,
            arguments,
            parameters,
            &mut value,
        )) && !crate::compat::cpp_try!(self.static_converted(
            single,
            ty.unqualified_type(),
            &mut value,
            false,
        )) {
            return Ok(false);
        }
        let mut item = zero_data_item();
        if !crate::compat::cpp_try!(self.static_item_value(ty, &value, &mut item,)) {
            return Ok(false);
        }
        if item.kind != DataItemKind::Zero {
            let size = crate::compat::cpp_try!(self.size_of(ty, 0));
            crate::compat::cpp_try!(vector::push(
                out,
                StaticPlacement {
                    offset: at,
                    size,
                    item,
                },
            ));
        }
        Ok(true)
    }
    pub fn static_parameter_value(
        &self,
        expr: Node<'u, Expr>,
        ty: &'u SemanticType,
        constructor: &'u FunctionEntity,
        arguments: &[Option<Node<'u, Expr>>],
        parameters: &[*const Entity],
        out: &mut StaticValue<'u>,
    ) -> Result<bool, SymbolFailure> {
        let e = WithoutParentheses(expr);
        let Some(facts) = e.get().facts.get() else {
            return Ok(false);
        };
        if facts.entity.is_null() || e.kind != ExprKind::Id {
            return Ok(false);
        }
        let mut i = 0u32;
        while (i as usize) < parameters.len() {
            if parameters[i as usize] != facts.entity.ptr().cast_const() {
                i = i.wrapping_add(1);
                continue;
            }
            let signature = constructor.base.r#type.get().must().canonical_type();
            let mut parameter = signature.param_list()[i as usize];
            let argument = if (i as usize) < arguments.len() {
                arguments[i as usize]
            } else if let Some(defaults) = constructor.default_arguments_slice() {
                defaults[i as usize].node()
            } else {
                None
            };
            let Some(argument) = argument else {
                return Ok(false);
            };
            if parameter.is_reference()
                || !crate::compat::cpp_try!(self.static_converted(argument, parameter, out, false,))
            {
                return Ok(false);
            }
            parameter = parameter.unqualified_type();
            let target = ty.unqualified_type();
            if ptr::eq(parameter, target) {
                return Ok(true);
            }
            let mut kind = IntegralKind::new(0, false, false, false);
            if out.kind != StaticValueKind::Integer
                || !IsIntegralLike(parameter)
                || !IsIntegralLike(target)
                || !IntegralKindOf(target, &mut kind)
                || kind.bits > 64
            {
                return Ok(false);
            }
            out.bits = ConvertIntegral(out.bits, kind);
            out.high = if kind.is_signed && (out.bits as i64) < 0 {
                u64::MAX
            } else {
                0
            };
            return Ok(true);
        }
        Ok(false)
    }
    #[inline(never)]
    pub fn define_global(
        &self,
        symbol: SymbolId,
        variable_ptr: &'u VariableEntity,
        mut initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<(), SymbolFailure> {
        let variable = variable_ptr;
        let ty = variable.base.r#type.get().must();
        self.static_scope_.set(
            variable
                .templ
                .get()
                .and_then(|templ| templ.scope.handle())
                .or_else(|| variable.base.owner.handle())
                .map(|scope| self.unit_graph().arena.own_graph(scope)),
        );
        if initializer.is_none() && !variable.member.get() && !variable.member_initializer.is_null()
        {
            initializer = variable.member_initializer.ref_node();
        }
        let names = self.begin_temporary_names(Some(variable), symbol);
        let metadata = crate::compat::cpp_try!(self.variable_metadata(variable, symbol));
        let outcome = crate::compat::cpp_try!(self.static_global(
            symbol,
            variable,
            initializer,
            location,
            metadata,
        ));
        self.end_temporary_names(&names);
        let dynamic = outcome.dynamic;
        let table_only = outcome.table_only;
        let evaluated = outcome.evaluated;
        let mut guard = kNoId;
        let mut constructed = kNoId;
        let registered = (self.object_mode_.get() || variable.is_thread_local().get())
            && FunctionLowering::needs_destruction(ty);
        let per_thread = variable.is_thread_local().get() && (dynamic || registered);
        if per_thread {
            guard = crate::compat::cpp_try!(self.thread_local_initialization(
                symbol,
                variable,
                initializer,
                location,
                dynamic,
            ));
        } else if variable.is_thread_local().get()
            && self.tls_wrappers_.find(ptr::from_ref(variable).cast()) != PointerMap::kMissing
        {
            let wrapper =
                crate::compat::cpp_try!(self.thread_local_wrapper_symbol(symbol, variable, true,));
            if !self.thread_local_wrapper_complete(wrapper) {
                {
                    let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                        self,
                        wrapper,
                        None,
                        EntryVariant::Complete,
                    ));
                    crate::compat::cpp_try!(
                        scope.lowering().lower_thread_local_wrapper(kNoId, symbol)
                    );
                }
                crate::compat::cpp_try!(self.release_definition(wrapper));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .functions
                        .set(self.counters_.functions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    {
                        let mut counter = self.counters_.functions.get();
                        counter.pre_increment();
                        self.counters_.functions.set(counter);
                    }
                }
            }
        } else if dynamic
            && self.program_.symbol(symbol as usize).metadata.facts.binding == SBM_WEAK
        {
            if FunctionLowering::needs_destruction(ty) && !registered {
                {
                    let name = self.program_.symbol(symbol as usize).name;
                    let mut spelling = crate::compat::cpp_try!(
                        self.program_
                            .spelling_bytes_with(name, ByteString::from_bytes)
                    );
                    crate::compat::cpp_try!(spelling.append(b"_constructed"));
                    constructed = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes(),));
                }
                let mut flag = zero_global();
                flag.typed = true;
                flag.r#type = Type::scalar(TypeKind::I8);
                flag.init = GlobalInit::Zero;
                crate::compat::cpp_try!(self.program_.declare_global(
                    constructed,
                    SymbolKind::GlobalDefinition,
                    &flag,
                ));
                self.program_
                    .set_symbol_binding(constructed as usize, SBM_INTERNAL);
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .globals
                        .set(self.counters_.globals.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    {
                        let mut counter = self.counters_.globals.get();
                        counter.pre_increment();
                        self.counters_.globals.set(counter);
                    }
                }
            }
            let function = crate::compat::cpp_try!(self.initializer_function());
            let unordered = crate::compat::cpp_try!(self.unordered_guard(symbol, variable));
            crate::compat::cpp_try!(function.lower_unordered_initializer(
                (symbol, unordered),
                constructed,
                variable,
                initializer,
                location,
                (true, registered),
            ));
        } else if dynamic {
            if FunctionLowering::object_class(ty).is_some() && !ty.is_reference() {
                crate::compat::cpp_try!(
                    crate::compat::cpp_try!(self.initializer_function()).construct_global(
                        symbol,
                        variable,
                        initializer,
                        location,
                    )
                );
            } else {
                crate::compat::cpp_try!(
                    crate::compat::cpp_try!(self.initializer_function()).lower_dynamic_initializer(
                        symbol,
                        variable,
                        initializer.must(),
                        location,
                    )
                );
            }
            if registered {
                crate::compat::cpp_try!(
                    crate::compat::cpp_try!(self.initializer_function())
                        .register_destruction(symbol, ty, location, false)
                );
            }
        } else if evaluated {
            if let Some(constructor) = variable.constructor.get()
                && !constructor.trivial.get()
            {
                crate::compat::cpp_try!(self.demand(constructor, EntryVariant::Complete,));
            }
            crate::compat::cpp_try!(self.demand_constructions(initializer));
        } else if initializer.is_none()
            && !variable.constructor.is_null()
            && !ty.is_reference()
            && !table_only
        {
            let cls = FunctionLowering::object_class(ty).must();
            let mut owner = cls.base.owner.get();
            while let Some(scope) = owner.filter(|scope| scope.kind == ScopeKind::Class) {
                owner = scope.entity.get().must().owner.get();
            }
            let internal = owner.is_some_and(|scope| {
                scope.kind == ScopeKind::Namespace
                    && scope.entity.handle().is_some_and(|entity| {
                        entity
                            .cast::<super::super::entity_records_h::NamespaceEntity>()
                            .internal
                            .get()
                    })
            });
            if !internal && !cls.members.is_null() {
                crate::compat::cpp_try!(self.initializer_function());
            }
        }
        if !dynamic && !table_only {
            let mut index = self
                .unit_graph()
                .initializer_constructor_heads
                .find(initializer.map_or(ptr::null(), |init| ptr::from_ref(init.get()).cast()));
            while index != PointerMap::kMissing {
                let entry = self
                    .unit_graph()
                    .initializer_constructors
                    .at(index as usize);
                crate::compat::cpp_try!(self.demand(entry.constructor, EntryVariant::Complete,));
                index = entry.next;
            }
        }
        crate::compat::cpp_try!(self.define_thread_local_wrapper(variable, symbol, per_thread));
        if registered
            && !dynamic
            && !variable.is_thread_local().get()
            && self.program_.symbol(symbol as usize).metadata.facts.binding == SBM_WEAK
        {
            let function = crate::compat::cpp_try!(self.initializer_function());
            let unordered = crate::compat::cpp_try!(self.unordered_guard(symbol, variable));
            crate::compat::cpp_try!(function.lower_unordered_initializer(
                (symbol, unordered),
                kNoId,
                variable,
                initializer,
                location,
                (false, true),
            ));
        } else if registered && !dynamic && !per_thread {
            crate::compat::cpp_try!(
                crate::compat::cpp_try!(self.initializer_function())
                    .register_destruction(symbol, ty, location, false)
            );
        } else if FunctionLowering::needs_destruction(ty) && !registered {
            crate::compat::cpp_try!(self.finalize(symbol, ty, location, guard));
            let at_index = self.finalizers_.len() - 1;
            self.finalizers_.update_at(at_index, |updated| {
                updated.constructed = constructed;
            });
        }
        self.static_scope_.set(None);
        Ok(())
    }

    fn define_thread_local_wrapper(
        &self,
        variable: &'u VariableEntity,
        symbol: SymbolId,
        per_thread: bool,
    ) -> Result<(), SymbolFailure> {
        if variable.is_thread_local().get()
            && !per_thread
            && (!self.analyzer().c_source() || self.darwin_host_objects())
            && !crate::compat::cpp_try!(self.unit_local_variable(variable))
        {
            let entry =
                crate::compat::cpp_try!(self.thread_local_init_entry(symbol, variable, true,));
            {
                let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                    self,
                    entry,
                    None,
                    EntryVariant::Complete,
                ));
                crate::compat::cpp_try!(scope.lowering().finish_initializer());
            }
            crate::compat::cpp_try!(self.release_definition(entry));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .functions
                    .set(self.counters_.functions.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.functions.get();
                    counter.pre_increment();
                    self.counters_.functions.set(counter);
                }
            }
            if self.tls_wrappers_.find(ptr::from_ref(variable).cast()) == PointerMap::kMissing {
                let wrapper = crate::compat::cpp_try!(
                    self.thread_local_wrapper_symbol(symbol, variable, false)
                );
                if !self.thread_local_wrapper_complete(wrapper) {
                    {
                        let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                            self,
                            wrapper,
                            None,
                            EntryVariant::Complete,
                        ));
                        crate::compat::cpp_try!(
                            scope.lowering().lower_thread_local_wrapper(kNoId, symbol)
                        );
                    }
                    crate::compat::cpp_try!(self.release_definition(wrapper));
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.counters_
                            .functions
                            .set(self.counters_.functions.get().wrapping_add(1));
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        {
                            let mut counter = self.counters_.functions.get();
                            counter.pre_increment();
                            self.counters_.functions.set(counter);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    pub fn unordered_guard(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
    ) -> Result<SymbolId, SymbolFailure> {
        let member_name = self.program_.symbol(global as usize).name;
        let abi_name = crate::compat::cpp_try!(self.variable_name(variable));
        let spelling =
            crate::compat::cpp_try!(self.special_object(ABI_TARGET_GUARD_VARIABLE, abi_name,));
        let guard;
        {
            let mut named = crate::compat::cpp_try!(
                self.program_
                    .spelling_bytes_with(member_name, ByteString::from_bytes)
            );
            crate::compat::cpp_try!(named.insert_prefix(b"__cppgm_guard__"));
            guard = crate::compat::cpp_try!(self.new_symbol(named.as_bytes()));
        }
        let mut flag = zero_global();
        flag.typed = true;
        flag.r#type = Type::scalar(TypeKind::I64);
        flag.init = GlobalInit::Zero;
        crate::compat::cpp_try!(self.program_.declare_global(
            guard,
            SymbolKind::GlobalDefinition,
            &flag,
        ));
        self.program_.set_symbol_binding(guard as usize, SBM_WEAK);
        let visibility = self.variable_visibility(variable);
        self.program_
            .set_symbol_visibility(guard as usize, visibility);
        let object = crate::compat::cpp_try!(self.intern_bytes(spelling.as_bytes()));
        self.program_.set_symbol_object(guard as usize, object);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(guard)
    }
    pub fn initializer_function(&self) -> Result<FunctionLowering<'_, 'a, 'u>, SymbolFailure> {
        if let Some(init) = crate::compat::cpp_try!(self.restore_init_if_present()) {
            return Ok(init);
        }
        let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_init"));
        self.init_symbol_.set(crate::compat::cpp_try!(
            self.new_symbol(spelling.as_bytes())
        ));
        drop(spelling);
        let signature = super::super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.init_symbol_.get(),
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_.set_symbol_role(
            self.init_symbol_.get() as usize,
            super::super::ir_symbol_model_h::SR_INIT,
        );
        self.program_
            .set_symbol_binding(self.init_symbol_.get() as usize, SBM_INTERNAL);
        let state = crate::compat::cpp_try!(crate::compat::owned::Owned::try_new_with(|| {
            FunctionLoweringState::new_detached(
                self,
                self.init_symbol_.get(),
                None,
                EntryVariant::Complete,
            )
        }));
        let installed = self.0.init_.get_or_init(|| state);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(FunctionLowering {
            lowering_: self,
            program_: &self.0.persistent_.program_,
            state_: installed.get(),
        })
    }
    pub fn thread_local_initialization(
        &self,
        global: SymbolId,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        dynamic: bool,
    ) -> Result<SymbolId, SymbolFailure> {
        let name = self.program_.symbol(global as usize).name;
        let base = crate::compat::cpp_try!(
            self.program_
                .spelling_bytes_with(name, ByteString::from_bytes)
        );
        let unordered = variable
            .templ
            .get()
            .is_some_and(|templ| !templ.pattern.is_null())
            && !crate::compat::cpp_try!(self.unit_local_variable(variable));
        let mut guard = kNoId;
        if self.program_.symbol(global as usize).metadata.facts.binding == SBM_WEAK {
            guard = crate::compat::cpp_try!(self.unordered_guard(global, variable));
        }
        if guard != kNoId {
            self.program_
                .set_symbol_storage(guard as usize, GSM_THREAD_LOCAL);
        }
        let init;
        if unordered {
            init = crate::compat::cpp_try!(self.thread_local_init_entry(global, variable, true,));
        } else {
            {
                let spelling = crate::compat::cpp_try!(ByteString::concat(
                    b"__cppgm_tls_init__",
                    base.as_bytes(),
                ));
                init = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes(),));
            }
            let signature = super::super::lowir_program_h::Signature {
                first_parameter: self.program_.parameters_len() as u32,
                parameter_count: 0,
                result: Type::scalar(TypeKind::Void),
                boundary: Default::default(),
            };
            let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
            crate::compat::cpp_try!(self.program_.declare_function(
                init,
                SymbolKind::FunctionDefinition,
                signature,
            ));
            self.program_
                .set_symbol_binding(init as usize, SBM_INTERNAL);
        }
        {
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                self,
                init,
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(scope.lowering().lower_thread_local_initializer(
                global,
                guard,
                variable,
                initializer,
                location,
                dynamic,
            ));
        }
        crate::compat::cpp_try!(self.release_definition(init));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        let mut entry = init;
        if !unordered {
            crate::compat::cpp_try!(self.thread_local_inits_.push(init,));
            entry = crate::compat::cpp_try!(self.unit_thread_local_init());
            if !crate::compat::cpp_try!(self.unit_local_variable(variable)) {
                let external =
                    crate::compat::cpp_try!(self.thread_local_init_entry(global, variable, true,));
                {
                    let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                        self,
                        external,
                        None,
                        EntryVariant::Complete,
                    ));
                    crate::compat::cpp_try!(scope.lowering().lower_forwarder(external, entry));
                }
                crate::compat::cpp_try!(self.release_definition(external));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.counters_
                        .functions
                        .set(self.counters_.functions.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    {
                        let mut counter = self.counters_.functions.get();
                        counter.pre_increment();
                        self.counters_.functions.set(counter);
                    }
                }
                if self.program_.symbol(global as usize).metadata.facts.binding == SBM_WEAK {
                    entry = external;
                }
            }
        }
        let wrapper =
            crate::compat::cpp_try!(self.thread_local_wrapper_symbol(global, variable, true,));
        if !self.thread_local_wrapper_complete(wrapper) {
            {
                let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                    self,
                    wrapper,
                    None,
                    EntryVariant::Complete,
                ));
                crate::compat::cpp_try!(scope.lowering().lower_thread_local_wrapper(entry, global));
            }
            crate::compat::cpp_try!(self.release_definition(wrapper));
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .functions
                    .set(self.counters_.functions.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.functions.get();
                    counter.pre_increment();
                    self.counters_.functions.set(counter);
                }
            }
        }
        Ok(guard)
    }
}
impl ProgramLowering<'_> {
    pub fn unit_thread_local_init(&self) -> Result<SymbolId, SymbolFailure> {
        if self.thread_local_init_.get() != kNoId {
            return Ok(self.thread_local_init_.get());
        }
        {
            let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_tls_init"));
            self.thread_local_init_.set(crate::compat::cpp_try!(
                self.new_symbol(spelling.as_bytes())
            ));
        }
        let signature = super::super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            self.thread_local_init_.get(),
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_
            .set_symbol_binding(self.thread_local_init_.get() as usize, SBM_INTERNAL);
        {
            let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_tls_guard"));
            self.thread_local_guard_.set(crate::compat::cpp_try!(
                self.new_symbol(spelling.as_bytes())
            ));
        }
        let mut flag = zero_global();
        flag.typed = true;
        flag.r#type = Type::scalar(TypeKind::I8);
        flag.init = GlobalInit::Zero;
        crate::compat::cpp_try!(self.program_.declare_global(
            self.thread_local_guard_.get(),
            SymbolKind::GlobalDefinition,
            &flag,
        ));
        self.program_
            .set_symbol_binding(self.thread_local_guard_.get() as usize, SBM_INTERNAL);
        self.program_
            .set_symbol_storage(self.thread_local_guard_.get() as usize, GSM_THREAD_LOCAL);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(self.thread_local_init_.get())
    }
    pub fn define_unit_thread_local_init(&self) -> Result<(), SymbolFailure> {
        if self.thread_local_init_.get() == kNoId {
            return Ok(());
        }
        struct RestoreInits<'a>(
            &'a crate::compat::reentrant::Slot<Vec<SymbolId>>,
            Vec<SymbolId>,
        );
        impl Drop for RestoreInits<'_> {
            fn drop(&mut self) {
                self.0.swap(&mut self.1);
            }
        }
        let mut inits = Vec::new();
        self.thread_local_inits_.swap(&mut inits);
        let inits_guard = RestoreInits(&self.thread_local_inits_, inits);
        {
            let unit = self.enter_synthetic_unit();
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                &unit,
                self.thread_local_init_.get(),
                None,
                EntryVariant::Complete,
            ));
            crate::compat::cpp_try!(
                scope
                    .lowering()
                    .lower_thread_local_inits(self.thread_local_guard_.get(), &inits_guard.1,)
            );
        }
        drop(inits_guard);
        crate::compat::cpp_try!(self.release_definition(self.thread_local_init_.get(),));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        self.thread_local_init_.set(kNoId);
        self.thread_local_guard_.set(kNoId);
        self.thread_local_inits_.clear();
        Ok(())
    }
    #[inline(never)]
    pub fn finalizer_function(&self) -> Result<(), SymbolFailure> {
        if self.finalizers_.is_empty() {
            return Ok(());
        }
        let symbol;
        {
            let spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"__cppgm_fini"));
            symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        }
        let signature = super::super::lowir_program_h::Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: Type::scalar(TypeKind::Void),
            boundary: Default::default(),
        };
        let signature = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDefinition,
            signature,
        ));
        self.program_
            .set_symbol_role(symbol as usize, super::super::ir_symbol_model_h::SR_FINI);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_INTERNAL);
        {
            let unit = self.enter_synthetic_unit();
            let scope = crate::compat::cpp_try!(FunctionLoweringScope::new(
                &unit,
                symbol,
                None,
                EntryVariant::Complete,
            ));
            let body = scope.lowering();
            let mut i = self.finalizers_.len();
            while i != 0 {
                i -= 1;
                let finalizer = self.finalizers_.at(i);
                crate::compat::cpp_try!(body.finalize_global(&finalizer));
            }
            crate::compat::cpp_try!(body.finish_initializer());
        }
        self.finalizers_.clear();
        crate::compat::cpp_try!(self.release_definition(symbol));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .functions
                .set(self.counters_.functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.functions.get();
                counter.pre_increment();
                self.counters_.functions.set(counter);
            }
        }
        Ok(())
    }
}
