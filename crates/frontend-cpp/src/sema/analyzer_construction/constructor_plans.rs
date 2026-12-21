use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn constructor_plan(
        &self,
        constructor: InArena<'a, FunctionEntity>,
        entity_ref: &'a ClassEntity,
        list: Option<RefNode<'a, CtorInitializer>>,
        scope: Option<ArenaNode<'a, Scope>>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let saved_scope = self.expression_scope_.get();
        self.expression_scope_.set(scope);
        let count = entity_ref
            .base_count
            .get()
            .wrapping_add(entity_ref.member_count.get())
            .wrapping_add(IndirectVirtualBases(entity_ref));
        let inits_alloc = crate::compat::cpp_try!(
            self.arena_
                .alloc_zeroed_cell_slice::<SubobjectInit>(count.max(1) as usize)
        );
        let mut index = 0usize;
        let mut bases = entity_ref.bases.get();
        while let Some(base) = bases {
            inits_alloc
                .node_at(index)
                .set_link_ref(|i| &i.base, Some(base));
            index = index.wrapping_add(1);
            bases = base.next.get();
        }
        crate::compat::cpp_try!(self.member_plans(entity_ref, inits_alloc, index));
        index = index.wrapping_add(entity_ref.member_count.get() as usize);
        for vbase in virtual_bases_of(entity_ref) {
            if !vbase.direct {
                inits_alloc
                    .node_at(index)
                    .set_link_ref(|i| &i.base, Some(vbase.base_record()));
                index = index.wrapping_add(1);
            }
        }
        let constructor_ref = constructor.as_ref();
        let inits_nodes = inits_alloc.prefix(count);
        constructor.set_packed_cell_slice(|f| &f.inits, inits_nodes);
        let is_union = entity_ref.key.get() == TokenKind::KW_UNION;
        let mut variant_designated = false;
        if let Some(list) = list {
            let initializers = list.get().initializers.as_slice();
            for written in initializers {
                let target = crate::compat::cpp_try!(self.mem_initializer_target(
                    inits_nodes,
                    entity_ref,
                    written,
                    scope,
                ));
                let Some(target) = target else {
                    if initializers.len() != 1 {
                        return Err(Self::error(
                            self,
                            written.location,
                            Message::new(
                                c"a delegating mem-initializer is not the only mem-initializer",
                            ),
                        ));
                    }
                    constructor.set_packed_cell_slice(|f| &f.inits, inits_alloc.prefix(0));
                    crate::compat::cpp_try!(self.delegate_construction(
                        constructor,
                        entity_ref,
                        written,
                        scope,
                    ));
                    self.expression_scope_.set(saved_scope);
                    return Ok(());
                };
                if !target.mem_initializer.is_null() {
                    return Err(Self::error(
                        self,
                        written.location,
                        Message::new(c"a member or base initialized twice"),
                    ));
                }
                target.set_link_ref(|t| &t.mem_initializer, Some(written));
            }
        }
        let inits = inits_nodes.as_slice();
        if is_union && list.is_some() {
            for init in inits {
                let designation = if init.designated() {
                    Self::plan_designated(init)
                } else {
                    None
                };
                if let Some(designation) = designation
                    && variant_designated
                {
                    return Err(Self::error(
                        self,
                        designation.location,
                        Message::new(c"a union's constructor initializes several members"),
                    ));
                }
                variant_designated = variant_designated || designation.is_some();
            }
        }
        let user = !constructor_ref.body.is_null() && user_provided(constructor_ref);
        let definition = user
            || (constructor_ref.synthesized.get()
                && user_provided(constructor_ref)
                && constructor_ref.inherited.is_null());
        constructor_ref.temporary_reference_initializer.set(false);
        let saved_object = self.base_object_.get();
        for plan_idx in 0..count as usize {
            let plan_node = inits_nodes.node_at(plan_idx);
            let plan = plan_node.as_ref();
            let inherited = if let Some(base) = plan.base.get()
                && !constructor_ref.inherited.is_null()
            {
                crate::compat::cpp_try!(self.inherited_base_constructor(constructor_ref, base))
            } else {
                None
            };
            self.base_object_.set(if !plan.base.is_null() {
                Some(entity_ref)
            } else {
                None
            });
            self.expression_scope_.set(scope);
            if let Some(base) = plan.base.get()
                && let Some(written) = plan.mem_initializer.get()
            {
                let mut view = mem_initializer_view(written);
                let base_class = base.class();
                let ctor = crate::compat::cpp_try!(self.initialize_class_view(
                    Some(base_class),
                    base_class.base.r#type.get(),
                    view.as_view(),
                    scope,
                    written.location,
                    false,
                ));
                plan_node.set_link(|p| &p.constructor, ctor);
                if !self.failed()
                    && crate::compat::cpp_try!(self.reference_member_temporary(
                        req(base_class.base.r#type.get()),
                        view.as_view(),
                    ))
                {
                    return Err(Self::error(
                        self,
                        written.location,
                        Message::new(
                            c"a temporary bound to a reference subobject in a base initializer (CWG1696)",
                        ),
                    ));
                }
            } else if let Some(inherited) = inherited {
                plan_node.set_link_ref(|p| &p.constructor, Some(inherited));
                plan.set_forwards(true);
            } else if let Some(base) = plan.base.get() {
                let ctor =
                    crate::compat::cpp_try!(self.default_constructor(base.class(), location));
                plan_node.set_link(|p| &p.constructor, ctor);
                if user && let Some(ctor) = ctor {
                    crate::compat::cpp_try!(self.odr_use_node(ctor, true, None));
                }
            } else {
                crate::compat::cpp_try!(self.member_plan(
                    plan_node,
                    is_union,
                    variant_designated,
                    user,
                    scope,
                    location,
                ));
            }
            if self.cxx20_.get()
                && self.semantic()
                && !constructor_ref.is_consteval().get()
                && !self.failed()
            {
                crate::compat::cpp_try!(self.check_immediate_subobject(plan, location));
            }
            let temporary = temporary_reference_init(plan);
            constructor_ref
                .temporary_reference_initializer
                .set(constructor_ref.temporary_reference_initializer.get() || temporary);
            if definition && temporary {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"a constructor definition binds a reference subobject to a temporary (CWG1696)",
                    ),
                ));
            }
            if user && self.deferring_reserved_.get() == 0 {
                crate::compat::cpp_try!(self.check_initializer_destruction(
                    plan,
                    entity_ref,
                    scope.map(ArenaNode::as_ref),
                    location,
                    is_union,
                ));
            }
        }
        self.base_object_.set(saved_object);
        self.expression_scope_.set(saved_scope);
        Ok(())
    }
    pub(super) fn reference_member_temporary(
        &self,
        ty: &'a Type,
        initializer: &DraftView<'a, Initializer>,
    ) -> Result<bool, AnalyzerFailure> {
        if !reference_subobjects(ty) {
            return Ok(false);
        }
        if initializer.kind == InitializerKind::Parenthesized {
            let arguments = initializer.opt_child_nodes(|i| &i.arguments);
            if !ty.is_reference() && IsSubaggregate(ty) {
                if arguments.len() == 1
                    && let Some(first) = arguments[0]
                    && let Some(facts) = first.get().facts.get()
                    && let Some(arg_ty) = facts.r#type.get()
                    && ClassOfRef(arg_ty).is_some()
                {
                    return Ok(false);
                }
                let mut next = 0;
                return self.reference_temporary_members(
                    ty,
                    None,
                    arguments,
                    initializer.location,
                    &mut next,
                );
            }
            if arguments.len() != 1 {
                return Ok(false);
            }
            return self.reference_temporary_expression(ty, req(arguments[0]));
        }
        let Some(expr) = initializer.opt_child(|i| &i.expression) else {
            return Ok(false);
        };
        self.reference_temporary_expression(ty, expr)
    }
    pub(super) fn reference_temporary_expression(
        &self,
        ty: &'a Type,
        expression: Node<'a, Expr>,
    ) -> Result<bool, AnalyzerFailure> {
        if !reference_subobjects(ty) {
            return Ok(false);
        }
        crate::compat::cpp_try!(Self::check_stack(self, expression.location));
        let e = WithoutParentheses(expression);
        let Some(facts) = e.get().facts.get() else {
            return Ok(false);
        };
        if ty.is_reference() {
            let Some(list) = e.downcast::<BracedInitList>() else {
                return Ok(crate::compat::cpp_try!(
                    ConstantInterpreter::binds_temporary(e, facts.conversion.borrow())
                ));
            };
            let elements = list.get().elements.as_nodes();
            return Ok(facts.r#type.get().is_none_or(|t| !t.is_reference())
                || elements.len() != 1
                || crate::compat::cpp_try!(
                    self.reference_temporary_expression(ty, req(elements[0]))
                ));
        }
        let Some(list) = e.downcast::<BracedInitList>() else {
            return Ok(false);
        };
        if facts.single_class_element() || !IsSubaggregate(ty) {
            return Ok(false);
        }
        let mut next = 0;
        self.reference_temporary_members(
            ty,
            Some(list),
            list.get().elements.as_nodes(),
            list.get().base_.location,
            &mut next,
        )
    }
    pub(super) fn reference_temporary_members(
        &self,
        ty: &'a Type,
        list: Option<Node<'a, BracedInitList>>,
        elements: &[Option<Node<'a, Expr>>],
        location: u32,
        next: &mut u32,
    ) -> Result<bool, AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, location));
        if ty.kind == TypeKind::Array {
            let mut i = 0;
            while i < ty.bound && (*next as usize) < elements.len() {
                let before = *next;
                if crate::compat::cpp_try!(self.reference_temporary_element(
                    req(ty.element_type()),
                    list,
                    elements,
                    location,
                    next,
                )) {
                    return Ok(true);
                }
                if *next == before {
                    break;
                }
                i += 1;
            }
            return Ok(false);
        }
        let Some(cls) = ClassOfRef(ty) else {
            return Ok(false);
        };
        if !IsAggregateClass(cls) {
            return Ok(false);
        }
        if cls.key.get() == TokenKind::KW_UNION {
            let member = if let Some(list_node) = list {
                ListUnionMemberRef(cls, Some(list_node), *next)
            } else {
                UnionListMemberRef(cls, (*next as usize) >= elements.len())
            };
            return Ok(match member {
                Some(member) => crate::compat::cpp_try!(self.reference_temporary_element(
                    req(req(member.variable.get()).r#type.get()),
                    list,
                    elements,
                    location,
                    next,
                )),
                None => false,
            });
        }
        let mut member = cls.members.get();
        while let Some(current) = member
            && (*next as usize) < elements.len()
        {
            let var = req(current.variable.get());
            if !(current.bit_field.get() && var.name.is_null())
                && crate::compat::cpp_try!(self.reference_temporary_element(
                    req(var.r#type.get()),
                    list,
                    elements,
                    location,
                    next,
                ))
            {
                return Ok(true);
            }
            member = current.next.get();
        }
        Ok(false)
    }
    pub(super) fn reference_temporary_element(
        &self,
        ty: &'a Type,
        list: Option<Node<'a, BracedInitList>>,
        elements: &[Option<Node<'a, Expr>>],
        location: u32,
        next: &mut u32,
    ) -> Result<bool, AnalyzerFailure> {
        if (*next as usize) >= elements.len() {
            return Ok(false);
        }
        let e = req(elements[*next as usize]);
        if e.kind != ExprKind::BracedInit && IsSubaggregate(ty) && !InitializesSubaggregate(ty, e) {
            return self.reference_temporary_members(ty, list, elements, location, next);
        }
        *next += 1;
        self.reference_temporary_expression(ty, e)
    }
    pub(in super::super) fn member_plan(
        &self,
        init_node: ArenaNode<'a, SubobjectInit>,
        variant: bool,
        designated: bool,
        user: bool,
        scope: Option<ArenaNode<'a, Scope>>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let init = init_node.as_ref();
        let member = req(init.member.get());
        let Some(var_handle) = member
            .variable
            .handle()
            .and_then(|h| h.downcast::<VariableEntity>())
        else {
            return Ok(());
        };
        let variable = var_handle.get();
        let var_ty = req(variable.base.r#type.get());
        if let Some(written) = init.mem_initializer.get() {
            let mut view = mem_initializer_view(written);
            let ctor = crate::compat::cpp_try!(self.initialize_object_view(
                var_ty,
                view.as_view(),
                req(scope),
                written.location,
            ));
            init_node.set_link(|i| &i.constructor, ctor);
            if !self.failed()
                && crate::compat::cpp_try!(self.reference_member_temporary(var_ty, view.as_view()))
            {
                return Err(Self::error(
                    self,
                    written.location,
                    Message::new(
                        c"a temporary bound to a reference member in a constructor initializer (CWG1696)",
                    ),
                ));
            }
            return Ok(());
        }
        if let Some(inner_slice) = init_node.packed_cell_slice(|i| &i.inner) {
            let cls = req(object_class_ref(var_ty));
            let is_union = cls.key.get() == TokenKind::KW_UNION;
            let mut designations = 0u32;
            if is_union {
                for inner in inner_slice.as_slice() {
                    designations = designations.wrapping_add(u32::from(inner.designated()));
                }
            }
            if designations > 1 {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"a constructor initializes several members of an anonymous union",
                    ),
                ));
            }
            if !(variant && designated) || init.designated() {
                for idx in 0..inner_slice.len() as usize {
                    crate::compat::cpp_try!(self.member_plan(
                        inner_slice.node_at(idx),
                        is_union,
                        designations != 0,
                        user,
                        scope,
                        location,
                    ));
                }
            }
            return Ok(());
        }
        if variant && designated {
            return Ok(());
        }
        if variable.initializer_pending().get() {
            crate::compat::cpp_try!(
                self.instantiate_member_initializer(self.arena_.own_graph(var_handle))
            );
        }
        if let Some(default_init) = variable.member_initializer.get() {
            variable.initializer_used().set(true);
            init_node.set_link_ref(|i| &i.default_initializer, Some(default_init));
            init_node.set_link_ref(|i| &i.constructor, variable.constructor.get());
            return Ok(());
        }
        if variant {
            return Ok(());
        }
        if var_ty.is_reference() {
            if user {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a reference member is not initialized"),
                ));
            }
            self.plan_deleted_
                .set(self.plan_deleted_.get() || !variable.base.name.is_null());
            return Ok(());
        }
        if let Some(cls_handle) = object_class_handle(var_ty) {
            let cls = cls_handle.get();
            let ctor = crate::compat::cpp_try!(self.default_constructor(cls, location));
            init_node.set_link(|i| &i.constructor, ctor);
            if user
                && var_ty.kind != TypeKind::Array
                && let Some(ctor) = ctor
            {
                crate::compat::cpp_try!(self.odr_use_node(ctor, true, None));
            }
            let mut element = var_ty;
            while let Some(inner) = element.array_element() {
                element = inner;
            }
            if element.cv & kConst != 0 {
                crate::compat::cpp_try!(self.check_const_default(
                    cls,
                    init.constructor.get(),
                    location,
                ));
            }
            return Ok(());
        }
        let mut object = var_ty;
        while let Some(inner) = object.array_element() {
            object = inner;
        }
        if object.cv & kConst != 0 {
            if user {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a const member is not initialized"),
                ));
            }
            self.plan_deleted_.set(true);
        }
        Ok(())
    }
    pub(in super::super) fn mem_initializer_target(
        &self,
        inits: ArenaCellSlice<'a, SubobjectInit>,
        entity: &'a ClassEntity,
        initializer: &'a MemInitializer,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<Option<ArenaNode<'a, SubobjectInit>>, AnalyzerFailure> {
        let name = req(initializer.name.get());
        let name_ref = name.get();
        let last = name_ref.last_component();
        let decltype_name = !name_ref.qualified() && last.kind == NameComponentKind::Decltype;
        let mut result = LookupResult::default();
        let mut looked_up = 0;
        if !name_ref.qualified()
            && last.kind == NameComponentKind::Identifier
            && !last.has_arguments
        {
            let ident = req(last.identifier());
            result = crate::compat::cpp_try!(self.names_.members(
                req(entity.scope.get()),
                ident,
                LookupFilter::Ordinary,
            ));
            looked_up = 1;
            if !result.found() {
                result = crate::compat::cpp_try!(self.unqualified(
                    req(scope),
                    ident,
                    LookupFilter::Ordinary,
                ));
                looked_up = 2;
            }
        } else if !decltype_name {
            result = crate::compat::cpp_try!(self.lookup_name(
                name_ref,
                req(scope),
                LookupFilter::Ordinary,
            ));
        }
        if !decltype_name && !result.found() {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"the mem-initializer names nothing"),
            ));
        }
        if result.ambiguous {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"the mem-initializer name is ambiguous"),
            ));
        }
        let binding = result.binding;
        if let Some(binding) = binding.filter(|binding| binding.kind == BindingKind::Variable) {
            let variable = req(binding.entity.get_as::<VariableEntity>());
            let Some(mut member) = variable.data_member.get() else {
                return Err(Self::error(
                    self,
                    initializer.location,
                    Message::new(
                        c"the mem-initializer does not name a non-static data member of the class",
                    ),
                ));
            };
            if !variable.member.get() {
                return Err(Self::error(
                    self,
                    initializer.location,
                    Message::new(
                        c"the mem-initializer does not name a non-static data member of the class",
                    ),
                ));
            }
            let mut path = SmallList::<u32, 8>::new();
            let mut owner = req(variable.base.owner.get());
            let entity_scope = entity.scope.ptr();
            while !ptr::eq(owner, entity_scope) {
                let storage = if owner.kind == ScopeKind::Class {
                    owner
                        .entity
                        .get_as::<ClassEntity>()
                        .filter(|class| class.anonymous.get())
                        .and_then(|class| class.storage.get())
                        .filter(|storage| {
                            req(req(storage.entity.get()).owner.get()).kind == ScopeKind::Class
                        })
                } else {
                    None
                };
                let Some(storage) = storage else {
                    return Err(Self::error(
                        self,
                        initializer.location,
                        Message::new(
                            c"the mem-initializer does not name a non-static data member of the class",
                        ),
                    ));
                };
                crate::compat::cpp_try!(path.push(member.ordinal.get()));
                member = req(req(storage.entity.get_as::<VariableEntity>())
                    .data_member
                    .get());
                owner = req(req(member.variable.get()).owner.get());
            }
            let mut target =
                inits.node_at(entity.base_count.get().wrapping_add(member.ordinal.get()) as usize);
            for &ordinal in path.iter().rev() {
                target.set_designated(true);
                target = req(target.packed_cell_slice(|t| &t.inner)).node_at(ordinal as usize);
            }
            target.set_designated(true);
            return Ok(Some(target));
        }
        if !decltype_name
            && !binding.is_some_and(|binding| {
                matches!(binding.kind, BindingKind::Type | BindingKind::TypeAlias)
            })
        {
            return Err(Self::error(
                self,
                initializer.location,
                Message::new(c"the mem-initializer does not name a member or base"),
            ));
        }
        if looked_up == 1 && self.semantic() && self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(Self::check_access(
                self,
                binding.map(ArenaNode::as_ref),
                Some(entity),
                None,
                scope.map(ArenaNode::as_ref),
                initializer.location,
            ));
        } else if looked_up == 2
            && self.semantic()
            && self.template_depth_.get() == 0
            && let Some(binding) = binding
        {
            crate::compat::cpp_try!(Self::check_unqualified_access(
                self,
                binding.as_ref(),
                scope.map(ArenaNode::as_ref),
                initializer.location,
            ));
        }
        let named_type = if decltype_name {
            crate::compat::cpp_try!(self.decltype_type(last.decltype_operand(), scope))
        } else if let Some(binding) = binding {
            crate::compat::cpp_try!(self.binding_type(binding.as_ref(), initializer.location))
        } else {
            None
        };
        let Some(named_type) = named_type else {
            return Ok(None);
        };
        let named = ClassOfRef(named_type);
        if named.is_some_and(|named| ptr::eq(named, entity)) {
            return Ok(None);
        }
        let named_ptr = named.map_or(ptr::null(), ptr::from_ref);
        let mut index = 0usize;
        let mut base = entity.bases.get();
        while let Some(current) = base {
            if ptr::eq(current.base.ptr(), named_ptr) {
                if !current.is_virtual.get() {
                    for virtual_base in virtual_bases_of(entity) {
                        if ptr::eq(virtual_base.base_record().base.ptr(), named_ptr) {
                            return Err(Self::error(
                                self,
                                initializer.location,
                                Message::new(
                                    c"the mem-initializer names both a direct base and a virtual base",
                                ),
                            ));
                        }
                    }
                }
                return Ok(Some(inits.node_at(index)));
            }
            base = current.next.get();
            index = index.wrapping_add(1);
        }
        let start = entity
            .base_count
            .get()
            .wrapping_add(entity.member_count.get()) as usize;
        for idx in start..inits.len() as usize {
            let init = inits.node_at(idx);
            if let Some(init_base) = init.base.get()
                && ptr::eq(init_base.base.ptr(), named_ptr)
            {
                return Ok(Some(init));
            }
        }
        Err(Self::error(
            self,
            initializer.location,
            Message::new(c"the mem-initializer does not name a direct or virtual base"),
        ))
    }
    pub(super) fn delegate_construction(
        &self,
        constructor: InArena<'a, FunctionEntity>,
        entity_ref: &'a ClassEntity,
        initializer: &'a MemInitializer,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        let mut view = mem_initializer_view(initializer);
        let target = crate::compat::cpp_try!(self.initialize_class_view(
            Some(entity_ref),
            entity_ref.base.r#type.get(),
            view.as_view(),
            scope,
            initializer.location,
            false,
        ));
        let constructor_ref = constructor.as_ref();
        let mut next = target.map(ArenaNode::as_ref);
        while let Some(current) = next {
            if ptr::eq(current, constructor_ref) {
                return Err(Self::error(
                    self,
                    initializer.location,
                    Message::new(c"a constructor delegates to itself"),
                ));
            }
            next = current.delegate.get();
        }
        constructor.set_link_ref(|f| &f.delegation, Some(initializer));
        constructor.set_link(|f| &f.delegate, target);
        if let Some(target) = target
            && target.is_consteval().get()
            && !constructor_ref.is_consteval().get()
            && self.semantic()
        {
            crate::compat::cpp_try!(self.check_immediate_construction(
                ptr::from_ref(constructor_ref).cast(),
                req(entity_ref.base.r#type.get()),
                Some(ImmediateInitializer::MemInitializer(initializer)),
                target.as_ref(),
                initializer.location,
            ));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn instantiate_member_initializer(
        &self,
        member: ArenaNode<'a, VariableEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let member_ref = member.as_ref();
        member_ref.initializer_pending().set(false);
        let index = self
            .pending_member_initializers_
            .find(ptr::from_ref(member_ref).cast());
        if index == PointerMap::kMissing {
            return Ok(());
        }
        let pending = self.pending_member_scopes_.at(index as usize);
        let location = req(member_ref.member_initializer.get()).location;
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            location,
        ));
        InstantiationContext::with(self, depth, false, pending.limit, || {
            if member_ref.is_static.get() {
                let init = req(member_ref.member_initializer.get());
                self.initialize_variable(
                    member,
                    req(member_ref.base.r#type.get()),
                    init,
                    pending.scope,
                    location,
                )?;
                return self.record_constant_initializer(
                    member.as_in_arena(),
                    Some(init),
                    Some(pending.scope),
                );
            }
            self.member_default_initializer(member, pending.scope)
        })
    }
    #[inline(never)]
    pub(in super::super) fn member_default_initializer(
        &self,
        member: ArenaNode<'a, VariableEntity>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let member_ref = member.as_ref();
        if self.template_depth_.get() != 0 {
            if let Some(init) = member_ref.member_initializer.get() {
                crate::compat::cpp_try!(self.initializer_names(
                    RefNode::from_ref(init),
                    scope,
                    false,
                ));
            }
            return Ok(());
        }
        let saved_demanding = self.demanding_.get();
        let saved_epoch = self.current_epoch_.get();
        let mut context = BodyContext::zeroed();
        context.this_type = Some(crate::compat::cpp_try!(
            self.types_
                .pointer(req(req(req(member_ref.base.owner.get()).entity.get())
                    .r#type
                    .get()))
        ));
        context.closure_context = Some(member.upcast().as_graph_ref());
        let mut cls = req(req(member_ref.base.owner.get())
            .entity
            .get_as::<ClassEntity>());
        while cls.anonymous.get()
            && let Some(storage) = cls.storage.get()
            && let Some(owner) = req(storage.entity.get()).owner.get()
            && owner.kind == ScopeKind::Class
        {
            cls = req(owner.entity.get_as::<ClassEntity>());
        }
        crate::compat::cpp_try!(self.with_isolated_body_context(context, || {
            self.demanding_.set(None);
            self.current_epoch_.set(self.root_epoch_.get());
            let throwing = self.potentially_throwing_.get();
            let saved_active = cls.member_initializer_active.get();
            cls.member_initializer_active.set(true);
            let init_ref = req(member_ref.member_initializer.get());
            let init_view = DraftView::from_ref(init_ref);
            let var_ty = req(member_ref.base.r#type.get());
            let ctor = crate::compat::cpp_try!(self.initialize_object_view(
                var_ty,
                init_view,
                scope,
                init_ref.location,
            ));
            member.set_link(|m| &m.constructor, ctor);
            if !self.failed() {
                member_ref
                    .temporary_reference_initializer()
                    .set(crate::compat::cpp_try!(
                        self.reference_member_temporary(var_ty, init_view)
                    ));
            }
            let expression = init_ref.expression.get();
            member_ref.throwing_initializer().set(
                self.potentially_throwing_.get() != throwing
                    || match expression {
                        Some(expr) => crate::compat::cpp_try!(self.may_throw(expr, 0)),
                        None => false,
                    },
            );
            member_ref.initializer_typed().set(true);
            cls.member_initializer_active.set(saved_active);
            self.demanding_.set(saved_demanding);
            self.current_epoch_.set(saved_epoch);
            Ok::<(), AnalyzerFailure>(())
        }));
        self.typed_inheriting_plans(member_ref)
    }
    pub(in super::super) fn check_member_initializer_constructor(
        &self,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let blocked = match constructor {
            None => true,
            Some(constructor) => {
                (constructor.implicit.get() || constructor.defaulted.get())
                    && constructor.inherited.is_null()
                    && req(constructor.base.r#type.get())
                        .canonical_type()
                        .param_count()
                        == 0
            }
        };
        if blocked {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(
                    c"a default member initializer requires its enclosing defaulted constructor",
                ),
                false,
            ));
            return Ok(false);
        }
        Ok(true)
    }
    pub(in super::super) fn typed_inheriting_plans(
        &self,
        member: &'a VariableEntity,
    ) -> Result<(), AnalyzerFailure> {
        let mut cls = req(req(member.base.owner.get()).entity.get_as::<ClassEntity>());
        while cls.anonymous.get()
            && let Some(storage) = cls.storage.get()
            && let Some(owner) = req(storage.entity.get()).owner.get()
            && owner.kind == ScopeKind::Class
        {
            cls = req(owner.entity.get_as::<ClassEntity>());
        }
        if cls.inherits_constructors.is_null() {
            return Ok(());
        }
        if cls.literal_state.get() != 3 {
            cls.literal_state.set(0);
        }
        if member.constructor.is_null() && !member.temporary_reference_initializer().get() {
            return Ok(());
        }
        let cls_scope = req(cls.scope.get());
        let entry = self
            .names_
            .find(cls_scope, req(self.constructor_key_.get()));
        let mut node = entry.and_then(|entry| entry.functions);
        while let Some(current) = node {
            let constructor = req(req(current.get_same_link(|n| &n.binding))
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<FunctionEntity>));
            let ctor_ref = constructor.as_ref();
            if !ctor_ref.inherited.is_null()
                && ptr::eq(ctor_ref.base.owner.ptr(), cls_scope)
                && !ctor_ref.inits.is_null()
            {
                let inits = req(constructor.packed_cell_slice(|f| &f.inits));
                ctor_ref.temporary_reference_initializer.set(
                    typed_member_inits(inits, member)
                        || ctor_ref.temporary_reference_initializer.get(),
                );
            }
            node = current.get_same_link(|n| &n.next);
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn select_constructor(
        &self,
        entity: Option<&'a ClassEntity>,
        arguments: &[Option<Node<'a, Expr>>],
        kind: ConstructionKind,
        location: u32,
        elide: Option<&mut bool>,
        selection: Option<&Candidate<'a>>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let entity_ref = req(entity);
        let mut conversion_result = false;
        let chosen = if let Some(selection) = selection {
            *selection
        } else {
            self.overload_set_.clear();
            let mut set = Vec::new();
            self.overload_set_.swap(&mut set);
            let mut guard = RestoreVec {
                slot: &self.overload_set_,
                saved: set,
            };
            crate::compat::cpp_try!(self.constructor_candidates(
                Some(entity_ref),
                arguments,
                kind,
                &mut guard.saved,
            ));
            if guard.saved.is_empty() {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(c"no constructor for the initialization"),
                    false,
                ));
                return Ok(None);
            }
            let saved_direct = self.direct_class_.get();
            let saved_standard = self.standard_only_.get();
            let direct = kind == ConstructionKind::Direct || kind == ConstructionKind::DirectList;
            let list = kind == ConstructionKind::DirectList || kind == ConstructionKind::CopyList;
            self.direct_class_.set(if direct && arguments.len() == 1 {
                Some(entity_ref)
            } else {
                None
            });
            self.standard_only_
                .set(kind == ConstructionKind::Converting);
            let chosen = crate::compat::cpp_try!(self.best_viable(
                arguments,
                location,
                &guard.saved,
                None,
                true,
                (Some(entity_ref), list),
            ));
            conversion_result = self.elided_direct_sequence(&chosen).is_some();
            self.direct_class_.set(saved_direct);
            self.standard_only_.set(saved_standard);
            chosen
        };
        if conversion_result {
            let arg0 = req(arguments[0]);
            let source = req(WithoutParentheses(arg0).get().facts.get());
            let mut conversion = self.sequences_.at(chosen.first as usize);
            conversion.form = ConversionForm::Standard;
            conversion.target = entity_ref.base.r#type.get();
            conversion.result = entity_ref.base.r#type.get();
            conversion.temporary = false;
            let mut after = ConversionDraft::zeroed();
            after.form = ConversionForm::Standard;
            after.rank = ConversionRank::Exact;
            after.target = entity_ref.base.r#type.get();
            after.result = entity_ref.base.r#type.get();
            after.initialization = true;
            conversion.after = Some(crate::compat::cpp_try!(self.intern_conversion(&after)));
            crate::compat::cpp_try!(self.apply_user_conversion(
                DraftView::from_ref(source),
                &mut conversion,
                location,
            ));
            if req(conversion.constructor).is_consteval().get() {
                crate::compat::cpp_try!(self.check_immediate_conversion(arg0, &conversion));
            }
            crate::compat::cpp_try!(self.record_conversion(source, &conversion));
            return Ok(None);
        }
        let Some(selected) = crate::compat::cpp_try!(self.inherited_specialization(
            entity_ref,
            chosen.function,
            arguments.len() as u32,
            location,
        )) else {
            return Ok(None);
        };
        let selected_ref = selected.as_ref();
        if entity_ref.member_initializer_active.get()
            && !crate::compat::cpp_try!(
                self.check_member_initializer_constructor(Some(selected_ref), location)
            )
        {
            return Ok(None);
        }
        if kind == ConstructionKind::CopyList && selected_ref.is_explicit.get() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"copy-list-initialization selects an explicit constructor"),
                false,
            ));
            return Ok(None);
        }
        crate::compat::cpp_try!(self.check_not_deleted(selected_ref, location));
        crate::compat::cpp_try!(Self::check_special_access(
            self,
            Some(selected_ref),
            Some(entity_ref),
            self.expression_scope_.get().map(ArenaNode::as_ref),
            location,
            None,
        ));
        if let Some(elide) = elide
            && *elide
        {
            let binding = self.sequences_.at(chosen.first as usize);
            *elide = (selected_ref.copy_kind.get() == CopyKind::CopyConstructor
                || selected_ref.copy_kind.get() == CopyKind::MoveConstructor)
                && binding.form == ConversionForm::Reference
                && binding.constructor.is_none()
                && !binding.temporary;
            if *elide {
                return Ok(Some(selected));
            }
        }
        crate::compat::cpp_try!(self.convert_arguments(
            arguments,
            req(selected_ref.base.r#type.get()).canonical_type(),
            Some(&chosen),
            0,
        ));
        crate::compat::cpp_try!(self.odr_use_node(selected, true, None));
        if !selected_ref.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(Some(selected))
    }
    #[inline(never)]
    pub(in super::super) fn value_initialize(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let Some(ctor_node) = crate::compat::cpp_try!(self.default_constructor(entity, location))
        else {
            return Ok(None);
        };
        crate::compat::cpp_try!(self.odr_use_node(ctor_node, true, None));
        if !ctor_node.nothrow.get() {
            self.potentially_throwing_
                .set(self.potentially_throwing_.get().wrapping_add(1));
        }
        Ok(Some(ctor_node))
    }
    #[inline(always)]
    pub(in super::super) fn initialize_class_view(
        &self,
        entity: Option<&'a ClassEntity>,
        ty: Option<&'a Type>,
        init: &DraftView<'a, Initializer>,
        scope: Option<ArenaNode<'a, Scope>>,
        location: u32,
        complete_object: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        self.initialize_class(
            entity,
            ty,
            init.kind,
            init.opt_child(|i| &i.expression),
            init.opt_child_nodes(|i| &i.arguments),
            scope,
            location,
            complete_object,
        )
    }
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(in super::super) fn initialize_class(
        &self,
        entity: Option<&'a ClassEntity>,
        ty: Option<&'a Type>,
        init_kind: InitializerKind,
        init_expression: Option<Node<'a, Expr>>,
        init_arguments: &[Option<Node<'a, Expr>>],
        scope: Option<ArenaNode<'a, Scope>>,
        location: u32,
        complete_object: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        self.expression_scope_.set(scope);
        if !crate::compat::cpp_try!(self.require_complete(entity))
            || entity.is_none_or(|e| e.scope.is_null())
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"initialization of an incomplete class object"),
                true,
            ));
            return Ok(None);
        }
        let class = req(entity);
        let ty = req(ty);
        let scope_node = req(scope);
        let list = if init_kind == InitializerKind::Braced {
            init_expression.and_then(|e| e.downcast::<BracedInitList>())
        } else if init_kind == InitializerKind::Assign {
            let expr = req(init_expression);
            expr.downcast::<BracedInitList>()
        } else {
            None
        };
        if let Some(list) = list {
            let list_ref = list.get();
            let elements = list_ref.elements.as_nodes();
            let initializes_result = || -> Result<bool, AnalyzerFailure> {
                if !self.cxx17_.get() || !complete_object || elements.len() != 1 {
                    return Ok(false);
                }
                let source = req(elements[0]);
                if source.kind == ExprKind::BracedInit {
                    return Ok(false);
                }
                let from = if let Some(facts) = source.get().facts.get() {
                    Some(facts)
                } else {
                    crate::compat::cpp_try!(self.typed(Some(source), scope_node))
                };
                let Some(from) = from else {
                    return Ok(true);
                };
                let Some(source_type) = from.r#type.get() else {
                    return Ok(false);
                };
                if from.category() != ValueCategory::PRValue
                    || !ClassOfRef(source_type).is_some_and(|c| ptr::eq(c, class))
                {
                    return Ok(false);
                }
                self.arena_
                    .set_ast_link_node(list, |l| &l.result_source, Some(source));
                crate::compat::cpp_try!(self.new_facts_node(
                    list.upcast(),
                    Some(ty.unqualified_type()),
                    ValueCategory::PRValue,
                ));
                Ok(true)
            };
            if IsAggregateClass(class) {
                if crate::compat::cpp_try!(initializes_result()) {
                    return Ok(None);
                }
                if !list_ref.items.has_designators() && elements.len() == 1 {
                    let element = req(elements[0]);
                    if element.kind != ExprKind::BracedInit {
                        if element.get().facts.is_null()
                            && crate::compat::cpp_try!(self.typed(Some(element), scope_node))
                                .is_none()
                        {
                            return Ok(None);
                        }
                        if crate::compat::cpp_try!(self.same_class_source(class, element)) {
                            let kind = if init_kind == InitializerKind::Braced {
                                ConstructionKind::Direct
                            } else {
                                ConstructionKind::Copy
                            };
                            let constructor = crate::compat::cpp_try!(self.copy_initialization(
                                (Some(class), element),
                                kind,
                                location,
                                false,
                                None,
                                complete_object,
                            ));
                            let facts = crate::compat::cpp_try!(self.new_facts_node(
                                list.upcast(),
                                Some(ty.unqualified_type()),
                                ValueCategory::PRValue,
                            ));
                            facts.set_single_class_element(true);
                            facts.set_link(|f| &f.entity, constructor.map(ArenaNode::upcast));
                            return Ok(constructor);
                        }
                    }
                }
                crate::compat::cpp_try!(self.aggregate_initialize(list, Some(class), scope_node,));
                let facts = crate::compat::cpp_try!(self.new_facts_node(
                    list.upcast(),
                    Some(ty.unqualified_type()),
                    ValueCategory::PRValue,
                ));
                if self
                    .flexible_list_
                    .get()
                    .is_some_and(|fl| ptr::eq(fl.as_ptr(), list.as_ptr()))
                    && self.flexible_given_.get()
                {
                    facts.or_flags(kFlexibleElements);
                    self.flexible_given_.set(false);
                }
                return Ok(None);
            }
            if list_ref.items.has_designators() {
                return Err(Self::error(
                    self,
                    list_ref.base_.location,
                    Message::new(c"designated initializers of a class that is no aggregate"),
                ));
            }
            if self.initializer_list_element(Some(ty)).is_some() {
                crate::compat::cpp_try!(self.initializer_list_object(list, ty, scope_node));
                return Ok(None);
            }
            let facts = crate::compat::cpp_try!(self.new_facts_node(
                list.upcast(),
                Some(ty.unqualified_type()),
                ValueCategory::PRValue,
            ));
            if elements.is_empty()
                && (crate::compat::cpp_try!(self.implicit_constructor(class)).is_some()
                    || self.failed())
            {
                let constructor = crate::compat::cpp_try!(self.value_initialize(class, location));
                facts.set_link(|f| &f.entity, constructor.map(ArenaNode::upcast));
                if init_kind == InitializerKind::Assign
                    && constructor.is_some_and(|constructor| constructor.is_explicit.get())
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        location,
                        Message::new(c"copy-list-initialization selects an explicit constructor"),
                        false,
                    ));
                }
                return Ok(constructor);
            }
            for &element in elements {
                let element = req(element);
                if !element.get().facts.is_null() {
                    continue;
                }
                if let Some(braced) = element.downcast::<BracedInitList>() {
                    crate::compat::cpp_try!(self.braced_argument(braced, scope_node));
                } else {
                    crate::compat::cpp_try!(self.typed(Some(element), scope_node));
                }
                if self.failed() {
                    return Ok(None);
                }
            }
            let kind = if init_kind == InitializerKind::Braced {
                ConstructionKind::DirectList
            } else {
                ConstructionKind::CopyList
            };
            let constructor = crate::compat::cpp_try!(self.select_list_constructor(
                Some(class),
                Some(facts.as_ref()),
                list,
                kind,
                scope_node,
                location,
            ));
            if let Some(constructor) = constructor {
                facts.set_link(|f| &f.entity, Some(constructor.upcast()));
                return Ok(Some(constructor));
            }
            if self.failed() {
                return Ok(None);
            }
            if crate::compat::cpp_try!(initializes_result()) {
                return Ok(None);
            }
            let Some(constructor) = crate::compat::cpp_try!(self.select_constructor(
                Some(class),
                elements,
                kind,
                location,
                None,
                None,
            )) else {
                return Ok(None);
            };
            let parameters = req(constructor.as_ref().base.r#type.get()).canonical_type();
            let param_list = parameters.param_list();
            let limit = elements.len().min(param_list.len());
            for i in 0..limit {
                let element = req(elements[i]);
                let argument = WithoutParentheses(element);
                let conversion = req(argument.get().facts.get()).conversion.borrow();
                if conversion.is_some()
                    && !crate::compat::cpp_try!(self.check_narrowing(
                        argument,
                        conversion,
                        param_list[i],
                        scope_node,
                    ))
                {
                    return Ok(None);
                }
            }
            facts.set_link(|f| &f.entity, Some(constructor.upcast()));
            return Ok(Some(constructor));
        }
        self.initialize_class_without_list(
            class,
            init_kind,
            (init_expression, init_arguments),
            scope_node,
            location,
            complete_object,
        )
    }

    fn initialize_class_without_list(
        &self,
        class: &'a ClassEntity,
        init_kind: InitializerKind,
        (init_expression, init_arguments): (Option<Node<'a, Expr>>, &[Option<Node<'a, Expr>>]),
        scope_node: ArenaNode<'a, Scope>,
        location: u32,
        complete_object: bool,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if init_kind == InitializerKind::Parenthesized {
            let arguments = init_arguments;
            if arguments.is_empty() {
                return self.value_initialize(class, location);
            }
            for &argument in arguments {
                let argument = req(argument);
                if let Some(braced) = argument.downcast::<BracedInitList>() {
                    crate::compat::cpp_try!(self.braced_argument(braced, scope_node));
                } else {
                    crate::compat::cpp_try!(self.typed(Some(argument), scope_node));
                }
                if self.failed() {
                    return Ok(None);
                }
            }
            return self.direct_initialization(class, arguments, location, complete_object);
        }
        if init_kind != InitializerKind::Assign {
            return Err(Self::error(
                self,
                location,
                Message::new(c"only functions can be defaulted or deleted"),
            ));
        }
        let single = init_expression;
        if crate::compat::cpp_try!(self.typed(single, scope_node)).is_none() {
            return Ok(None);
        }
        let single = req(single);
        if !crate::compat::cpp_try!(self.check_resolved(single)) {
            return Ok(None);
        }
        if crate::compat::cpp_try!(self.same_class_source(class, single)) {
            return self.copy_initialization(
                (Some(class), single),
                ConstructionKind::Copy,
                location,
                false,
                None,
                complete_object,
            );
        }
        let written_facts = req(single.get().facts.get());
        let source = ClassOfRef(req(written_facts.r#type.get()));
        if source.is_some_and(|source| source.has_conversion_functions.get()) {
            let mut conversion = ConversionDraft::zeroed();
            if !crate::compat::cpp_try!(self.user_conversion(
                DraftView::from_ref(written_facts),
                req(class.base.r#type.get()),
                &mut conversion,
                false,
            )) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    Message::new(
                        c"no unambiguous user-defined conversion initializes the class object",
                    ),
                    false,
                ));
                return Ok(None);
            }
            if !req(conversion.constructor).constructor.get() {
                let facts = req(WithoutParentheses(single).get().facts.get());
                crate::compat::cpp_try!(self.apply_user_conversion(
                    DraftView::from_ref(facts),
                    &mut conversion,
                    location,
                ));
                if req(conversion.constructor).is_consteval().get() {
                    crate::compat::cpp_try!(self.check_immediate_conversion(single, &conversion));
                }
                crate::compat::cpp_try!(self.record_conversion(facts, &conversion));
                return Ok(None);
            }
        }
        let arguments = [Some(single)];
        let selected = crate::compat::cpp_try!(self.select_constructor(
            Some(class),
            &arguments,
            ConstructionKind::Converting,
            location,
            None,
            None,
        ));
        if selected.is_some() {
            crate::compat::cpp_try!(self.check_final_copy(class, location));
        }
        Ok(selected)
    }
}
