use super::*;
impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(in super::super) fn namespace_definition(
        &self,
        decl_node: Node<'a, NamespaceDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let decl = decl_node.get();
        if scope_ref.kind != ScopeKind::Namespace {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a namespace can only be defined in a namespace"),
            ));
        }
        let parent = scope
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<NamespaceEntity>();
        let key = if let Some(name) = decl.name.get() {
            name
        } else {
            crate::compat::cpp_try!(self.special_key_ref(c"<unnamed namespace>"))
        };
        let mut target: Option<ArenaNode<'a, Scope>> = None;
        if let Some(entry) = self.names_.find(scope_ref, key) {
            let binding = entry.r#type;
            if let Some(binding) = binding
                && binding.kind == BindingKind::Namespace
            {
                let existing = binding
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<NamespaceEntity>();
                if decl.is_inline && !existing.is_inline.get() {
                    return Err(Self::error(
                        self,
                        decl.base_.location,
                        Message::new(c"an extension cannot make a namespace inline"),
                    ));
                }
                target = existing.get_same_link(|e| &e.scope);
            } else if binding.is_some() || entry.value.is_some() {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(
                        if binding
                            .is_some_and(|binding| binding.kind == BindingKind::NamespaceAlias)
                        {
                            c"a namespace alias cannot be extended"
                        } else {
                            c"namespace name conflicts with an earlier declaration"
                        },
                    ),
                ));
            }
        }
        let target = if let Some(existing_target) = target {
            existing_target
        } else {
            let entity = crate::compat::cpp_try!(self.new_entity_node::<NamespaceEntity>(
                EntityKind::Namespace,
                decl.name.get(),
                Some(scope),
                None,
            ));
            let entity_ref = entity.as_ref();
            entity_ref
                .depth
                .set(parent.as_ref().depth.get().wrapping_add(1));
            entity_ref.is_inline.set(decl.is_inline);
            entity_ref
                .internal
                .set(decl.name.is_null() || parent.as_ref().internal.get());
            crate::compat::cpp_try!(self.agree_block_linkage(
                entity.as_graph_ref().upcast(),
                false,
                entity_ref.internal.get(),
                decl.base_.location,
            ));
            let new_target = crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::Namespace,
                Some(scope),
                Some(scope),
                Some(entity.upcast()),
                Some(if let Some(name) = decl.name.get() {
                    BorrowedCStr::new(name.spelling_cstr())
                } else {
                    BorrowedCStr::new(c"<unnamed>")
                }),
            ));
            entity.set_same_link(|e| &e.scope, Some(new_target));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Namespace,
                Some(key),
                Some(entity.upcast()),
                None,
            ));
            Binding::set_hidden(binding.as_ref(), true);
            crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
            if decl.name.is_null() || decl.is_inline {
                let next_ordinal = self.graph_.bindings.get().wrapping_add(1);
                let directive = crate::compat::cpp_try!(NamespaceList::alloc_in(
                    self.arena_,
                    new_target.as_graph_ref(),
                    scope_ref.directives.get(),
                    next_ordinal,
                ));
                self.graph_.bindings.set(next_ordinal);
                scope.set_link(|s| &s.directives, Some(directive));
            }
            if decl.is_inline {
                let member = crate::compat::cpp_try!(NamespaceList::alloc_in(
                    self.arena_,
                    new_target.as_graph_ref(),
                    parent.as_ref().inline_members.get(),
                    self.graph_.bindings.get(),
                ));
                parent.set_link(|p| &p.inline_members, Some(member));
            }
            new_target
        };
        let namespace = target.as_ref().entity.get_as::<NamespaceEntity>().must();
        if namespace.is_inline.get()
            && let Some(attrs) = decl.attributes.get()
        {
            let mut tags = Vec::new();
            crate::compat::cpp_try!(self.collect_abi_tags(
                Some(attrs),
                false,
                &mut tags,
                decl.name.get(),
            ));
            if !tags.is_empty() {
                crate::compat::cpp_try!(self.declare_abi_tags(
                    target.as_ptr().cast(),
                    &mut tags,
                    false,
                    decl.base_.location,
                ));
            }
        }
        self.declarations(&decl.declarations, target)
    }
    pub(in super::super) fn namespace_target(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<GraphRef<'a, NamespaceEntity>, AnalyzerFailure> {
        let last = name.last_component();
        if last.kind != NameComponentKind::Identifier || last.has_arguments {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"expected a namespace name"),
            ));
        }
        let result =
            crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Namespace));
        let binding = result.binding.must().as_ref();
        if binding.kind == BindingKind::NamespaceAlias {
            let alias = binding.entity.get_as::<NamespaceAliasEntity>().must();
            return Ok(alias.target.handle().must());
        }
        Ok(binding.entity.handle().must().cast::<NamespaceEntity>())
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn namespace_alias(
        &self,
        decl_node: Node<'a, NamespaceAliasDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl = decl_node.get();
        let target =
            crate::compat::cpp_try!(self.namespace_target(decl.target.get().must().get(), scope));
        let alias_name = decl.name.get().must();
        if let Some(entry) = self.names_.find(scope.as_ref(), alias_name) {
            if let Some(ty) = entry.r#type
                && ty.kind == BindingKind::NamespaceAlias
                && ty
                    .entity
                    .get_as::<NamespaceAliasEntity>()
                    .must()
                    .target
                    .ptr()
                    == target.as_ptr()
            {
                return Ok(());
            }
            if entry.r#type.is_some() || entry.value.is_some() {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"namespace alias conflicts with an earlier declaration"),
                ));
            }
        }
        let alias = crate::compat::cpp_try!(self.new_entity_node::<NamespaceAliasEntity>(
            EntityKind::NamespaceAlias,
            Some(alias_name),
            Some(scope),
            None,
        ));
        alias.set_link_graph(|a| &a.target, Some(target));
        if scope.kind == ScopeKind::Namespace {
            crate::compat::cpp_try!(self.agree_block_linkage(
                alias.as_graph_ref().upcast(),
                false,
                false,
                decl.base_.location,
            ));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::NamespaceAlias,
            Some(alias_name),
            Some(alias.upcast()),
            None,
        ));
        Binding::set_hidden(binding.as_ref(), true);
        crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn using_directive(
        &self,
        decl_node: Node<'a, UsingDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let scope_ref = scope.as_ref();
        let decl = decl_node.get();
        if scope_ref.kind == ScopeKind::Class {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-directive cannot appear in a class"),
            ));
        }
        let target =
            crate::compat::cpp_try!(self.namespace_target(decl.target.get().must().get(), scope));
        let target_scope = target.get().scope.handle().must();
        let next_ordinal = self.graph_.bindings.get().wrapping_add(1);
        let directive = crate::compat::cpp_try!(NamespaceList::alloc_in(
            self.arena_,
            target_scope,
            scope_ref.directives.get(),
            next_ordinal,
        ));
        self.graph_.bindings.set(next_ordinal);
        scope.set_link(|s| &s.directives, Some(directive));
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn using_declaration(
        &self,
        first: Node<'a, UsingDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        if first.using_enum {
            return self.using_enum(first, scope);
        }
        let mut declarators = Some(first);
        while let Some(part) = declarators {
            crate::compat::cpp_try!(self.using_declarator(part, None, scope));
            declarators = part.get().following.get();
        }
        Ok(())
    }
    pub(super) fn using_declarator(
        &self,
        decl_node: Node<'a, UsingDecl>,
        target_override: Option<RefNode<'a, Name>>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl = decl_node.get();
        if target_override.is_none() && decl.expanded_pack {
            for target in decl.expanded.iter() {
                crate::compat::cpp_try!(self.using_declarator(decl_node, target.get(), scope));
            }
            return Ok(());
        }
        if decl.pack && self.template_depth_.get() == 0 {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration expansion has no unexpanded parameter pack"),
            ));
        }
        let target = target_override.or_else(|| decl.target.get()).must();
        if !target.qualified() {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration needs a nested-name-specifier"),
            ));
        }
        let last = target.get().components.as_slice().last().must();
        if last.has_arguments {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration cannot name a template-id"),
            ));
        }
        if last.kind == NameComponentKind::Destructor || last.kind == NameComponentKind::Decltype {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration cannot name a destructor"),
            ));
        }
        let prefix = crate::compat::cpp_try!(self.name_prefix_of(target.get(), scope, false));
        let names_owner = if let [.., owner, _] = target.get().components.as_slice() {
            owner.kind == NameComponentKind::Identifier
                && last.kind == NameComponentKind::Identifier
                && owner.identifier_ptr() == last.identifier_ptr()
                && self.declaration_scope(scope.as_ref()).kind == ScopeKind::Class
        } else {
            false
        };
        if let Some(dependent) = prefix.dependent {
            if last.kind != NameComponentKind::Identifier || names_owner {
                return Ok(());
            }
            let ident = last.identifier().must();
            let where_ = self.declaration_scope_node(scope);
            if self.names_.find(where_.as_ref(), ident).is_none() {
                let binding =
                    crate::compat::cpp_try!(self.dependent_member_binding(dependent, ident));
                crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
            }
            return Ok(());
        }
        if let Some(entity_ref) = prefix.entity
            && let Some(base_ref) = entity_ref.downcast::<ClassEntity>()
            && last.kind == NameComponentKind::Identifier
            && (last.identifier_ptr() == entity_ref.name.get() || names_owner)
        {
            let where_node = self.declaration_scope_node(scope);
            let where_ = where_node.as_ref();
            if where_.kind != ScopeKind::Class {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"a constructor using-declaration outside a class"),
                ));
            }
            let derived = where_node
                .get_same_link(|s| &s.entity)
                .must()
                .cast::<ClassEntity>();
            let base = base_ref.get();
            if !Self::templated_class(Some(where_))
                && crate::compat::cpp_try!(self.base_specifier(derived.as_ref(), base)).is_none()
            {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"a constructor using-declaration must name a direct base"),
                ));
            }
            let mut prev: Option<ArenaNode<'a, InheritedConstructorBase>> = None;
            let mut cur = derived.get_same_link(|c| &c.inherits_constructors);
            while let Some(entry) = cur {
                if entry.base.ptr() == base_ref.as_ptr() {
                    return Ok(());
                }
                prev = Some(entry);
                cur = entry.get_same_link(|e| &e.next);
            }
            let entry = crate::compat::cpp_try!(self.arena_.alloc_node(InheritedConstructorBase {
                base: Link::null(),
                next: crate::compat::arena_link::SameArenaLink::null(),
            }));
            entry.set_link_graph(|e| &e.base, Some(base_ref));
            if let Some(prev) = prev {
                prev.set_same_link(|e| &e.next, Some(entry));
            } else {
                derived.set_same_link(|d| &d.inherits_constructors, Some(entry));
            }
            return Ok(());
        }
        self.introduce_using_target(decl, target, last, prefix, scope)
    }

    fn introduce_using_target(
        &self,
        decl: &'a UsingDecl,
        target: RefNode<'a, Name>,
        last: &'a crate::ast_names_h::NameComponent,
        prefix: crate::declaration_records_h::NamePrefix<'a>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let mut result = LookupResult::default();
        if last.kind == NameComponentKind::Identifier {
            result = crate::compat::cpp_try!(self.lookup_in(
                &prefix,
                last.identifier().must(),
                LookupFilter::Ordinary,
            ));
        }
        if !result.found()
            && target.global
            && target.components.len() == 1
            && last.kind == NameComponentKind::Identifier
        {
            result =
                crate::compat::cpp_try!(self.builtin_lookup(last.identifier().must(), result,));
        } else if let Some(prefix_scope) = prefix.scope {
            let prefix_scope = prefix_scope.get();
            let key = crate::compat::cpp_try!(self.declared_name(target.get(), prefix_scope)).key;
            crate::compat::cpp_try!(self.implicit_members_for(prefix_scope, key));
            result = crate::compat::cpp_try!(self.names_.qualified(
                prefix_scope,
                key.must(),
                LookupFilter::Ordinary,
            ));
        }
        if !result.found() && decl.if_exists {
            return Ok(());
        }
        if !result.found() {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"undeclared name in a using-declaration"),
            ));
        }
        if result.ambiguous {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"ambiguous name in a using-declaration"),
            ));
        }
        let selected_node = result.binding.must();
        let selected = selected_node.as_ref();
        if IsNamespaceBinding(Some(selected)) {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration cannot name a namespace"),
            ));
        }
        let enumerator = selected.kind == BindingKind::Enumerator;
        if !self.cxx20_.get()
            && enumerator
            && super::super::integral_arithmetic_h::IsScopedEnumeration(
                selected.r#type.get().must(),
            )
        {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a using-declaration cannot name a scoped enumerator"),
            ));
        }
        let selected_entity = selected.entity.get().must();
        let class_member = prefix
            .scope
            .is_some_and(|scope| scope.kind == ScopeKind::Class)
            || (enumerator
                && selected_entity
                    .owner
                    .get()
                    .is_some_and(|scope| scope.kind == ScopeKind::Class));
        if class_member && (!self.cxx20_.get() || !enumerator) {
            let receiving = self.declaration_scope(scope.as_ref());
            if receiving.kind != ScopeKind::Class {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"a class-member using-declaration outside a class"),
                ));
            }
            if self.cxx20_.get() && !Self::has_dependent_bases(Some(receiving)) {
                let base = prefix.scope.must().get().entity.get_as::<ClassEntity>();
                let derived = receiving.entity.get_as::<ClassEntity>();
                if !crate::compat::cpp_try!(self.conversions().is_base_of(base, derived)) {
                    return Err(Self::error(
                        self,
                        decl.base_.location,
                        Message::new(
                            c"a member using-declaration must name a base class or an enumerator",
                        ),
                    ));
                }
            }
        }
        let mut naming = if let Some(prefix_scope) = prefix.scope
            && prefix_scope.kind == ScopeKind::Class
        {
            prefix_scope.get().entity.get_as::<ClassEntity>()
        } else {
            None
        };
        let mut s = Some(scope.as_ref());
        while let Some(cur) = s {
            if naming.is_none() {
                break;
            }
            if Self::has_dependent_bases(Some(cur)) {
                naming = None;
            }
            s = cur.parent.get();
        }
        if selected.kind != BindingKind::Function {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(selected),
                naming,
                None,
                Some(scope.as_ref()),
                decl.base_.location,
            ));
            crate::compat::cpp_try!(self.introduce(selected_node, scope, decl.base_.location));
            return Ok(());
        }
        let mut conversion: Option<&'a Type> = None;
        if last.kind == NameComponentKind::Conversion {
            conversion = Some(
                crate::compat::cpp_try!(self.type_id(last.conversion().must().get(), scope))
                    .must()
                    .canonical_type(),
            );
        }
        let mut functions = SmallList::<ArenaNode<'a, Binding>, 8>::new();
        let mut function = result.functions;
        while let Some(candidate) = function {
            let binding_node = candidate.get_same_link(|n| &n.binding).must();
            let binding = binding_node.as_ref();
            if !Binding::invisible(binding)
                && conversion.is_none_or(|conv| {
                    binding
                        .entity
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element
                        .borrow()
                        .is_some_and(|elem| ptr::eq(elem, conv))
                })
            {
                crate::compat::cpp_try!(functions.push(binding_node));
            }
            function = candidate.get_same_link(|n| &n.next);
        }
        if functions.is_empty() {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"undeclared name in a using-declaration"),
            ));
        }
        for &binding in functions.iter() {
            crate::compat::cpp_try!(Self::check_access(
                self,
                Some(binding.as_ref()),
                naming,
                None,
                Some(scope.as_ref()),
                decl.base_.location,
            ));
        }
        self.introduce_functions(functions.as_slice(), scope, decl.base_.location)
    }

    pub(super) fn using_enum(
        &self,
        decl_node: Node<'a, UsingDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl = decl_node.get();
        let target = decl.target.get().must().get();
        let result =
            crate::compat::cpp_try!(self.lookup_name(target, scope, LookupFilter::Ordinary));
        if !result.found() {
            return Ok(());
        }
        let ty = crate::compat::cpp_try!(
            self.binding_type(result.binding.must().as_ref(), target.location,)
        )
        .must();
        let location = decl.base_.location;
        if ty.unqualified_type().kind != TypeKind::Enum || self.dependent_type(ty) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"using enum requires a non-dependent enumeration type"),
            ));
        }
        let enumeration = ty.unqualified_type().entity.get_as::<EnumEntity>().must();
        let Some(definition) = enumeration.definition.get() else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"using enum requires an enumeration definition"),
            ));
        };
        let source = if enumeration.scoped.get() {
            enumeration.scope.get().must()
        } else {
            enumeration.base.owner.get().must()
        };
        for enumerator in definition.enumerators.iter() {
            let entry = self
                .names_
                .find(source, enumerator.name.get().must())
                .must();
            crate::compat::cpp_try!(self.introduce(entry.value.must(), scope, location,));
        }
        Ok(())
    }
    pub(super) fn member_template_signature(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if function.conversion.get() {
            Ok(function.signature.get())
        } else {
            Ok(Some(crate::compat::cpp_try!(
                self.signature_of(function.signature.get().must())
            )))
        }
    }
    pub(in super::super) fn introduce_functions(
        &self,
        functions: &[ArenaNode<'a, Binding>],
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let where_ref = self.declaration_scope(scope.as_ref());
        let name = functions[0].as_ref().name.borrow().must();
        let templates = where_ref.kind == ScopeKind::Class
            && functions.iter().any(|&binding| {
                binding
                    .as_ref()
                    .entity
                    .get_as::<FunctionEntity>()
                    .must()
                    .templated
                    .get()
            });
        let initialized = MemberTemplateKey {
            scope: ptr::from_ref(where_ref),
            name: ptr::from_ref(name),
            head: ptr::null(),
            signature: 0,
        };
        if templates && !self.member_templates_.contains(&initialized) {
            crate::compat::cpp_try!(
                self.member_templates_
                    .insert(&initialized, &MemberTemplateSet::default())
            );
            if let Some(entry) = self.names_.find(where_ref, name) {
                let mut node = entry.functions.map(ArenaNode::as_ref);
                while let Some(cur) = node {
                    crate::compat::cpp_try!(
                        self.index_member_template(where_ref, cur.binding.get().must(),)
                    );
                    node = cur.next.get();
                }
            }
        }
        for &binding in functions.iter().rev() {
            let function = binding.as_ref().entity.get_as::<FunctionEntity>().must();
            if templates
                && function.templated.get()
                && !function
                    .base
                    .owner
                    .get()
                    .is_some_and(|owner| ptr::eq(owner, where_ref))
                && let Some(head) = head_ref(function)
            {
                let signature = crate::compat::cpp_try!(self.member_template_signature(function));
                let key = MemberTemplateKey {
                    scope: ptr::from_ref(where_ref),
                    name: ptr::from_ref(name),
                    head: head.shape.ptr(),
                    signature: crate::compat::cpp_try!(self.member_template_type_hash(signature)),
                };
                if let Some(set) = self.member_templates_.find(&key) {
                    let mut own = set.own;
                    while let Some(node) = own
                        && !crate::compat::cpp_try!(self.same_ordering_type(
                            node.as_ref().signature,
                            signature,
                            true,
                        ))
                    {
                        own = node.as_ref().next.get();
                    }
                    if own.is_some() {
                        continue;
                    }
                }
            }
            crate::compat::cpp_try!(self.introduce(binding, scope, location));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn index_member_template(
        &self,
        scope: &'a Scope,
        binding: &'a Binding,
    ) -> Result<(), AnalyzerFailure> {
        let Some(function_handle) = binding
            .entity
            .handle()
            .and_then(|e| e.downcast::<FunctionEntity>())
        else {
            return Ok(());
        };
        let function = function_handle.get();
        let Some(head) = head_ref(function) else {
            return Ok(());
        };
        if !function.templated.get()
            || !self.member_templates_.contains(&MemberTemplateKey {
                scope: ptr::from_ref(scope),
                name: binding.name.get(),
                head: ptr::null(),
                signature: 0,
            })
        {
            return Ok(());
        }
        let signature = crate::compat::cpp_try!(self.member_template_signature(function));
        let key = MemberTemplateKey {
            scope: ptr::from_ref(scope),
            name: binding.name.get(),
            head: head.shape.ptr(),
            signature: crate::compat::cpp_try!(self.member_template_type_hash(signature)),
        };
        let mut set = if let Some(existing) = self.member_templates_.find(&key) {
            existing
        } else {
            let empty = MemberTemplateSet::default();
            crate::compat::cpp_try!(self.member_templates_.insert(&key, &empty));
            empty
        };
        let is_own = function
            .base
            .owner
            .get()
            .is_some_and(|owner| ptr::eq(owner, scope));
        let next = if is_own { set.own } else { set.imported };
        let entry = crate::compat::cpp_try!(self.arena_.alloc_node(MemberTemplate {
            signature,
            function: function_handle,
            next: Cell::new(next),
        }));
        if is_own {
            set.own = Some(entry);
        } else {
            set.imported = Some(entry);
        }
        crate::compat::cpp_try!(self.member_templates_.set(&key, &set));
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn hide_imported_member_templates(
        &self,
        scope: &'a Scope,
        name: &'a Identifier,
        signature: Option<&'a Type>,
        shape: Option<&'a Type>,
    ) -> Result<(), AnalyzerFailure> {
        if !self.member_templates_.contains(&MemberTemplateKey {
            scope: ptr::from_ref(scope),
            name: ptr::from_ref(name),
            head: ptr::null(),
            signature: 0,
        }) {
            return Ok(());
        }
        let key = MemberTemplateKey {
            scope: ptr::from_ref(scope),
            name: ptr::from_ref(name),
            head: shape.map_or(ptr::null(), ptr::from_ref),
            signature: crate::compat::cpp_try!(self.member_template_type_hash(signature)),
        };
        let Some(mut set) = self.member_templates_.find(&key) else {
            return Ok(());
        };
        let mut prev: Option<ArenaNode<'a, MemberTemplate<'a>>> = None;
        let mut cur = set.imported;
        let mut head_changed = false;
        while let Some(candidate) = cur {
            let next = candidate.as_ref().next.get();
            if crate::compat::cpp_try!(self.same_ordering_type(
                signature,
                candidate.as_ref().signature,
                true,
            )) {
                crate::compat::cpp_try!(self.names_.remove_function(
                    scope,
                    name,
                    candidate.as_ref().function.upcast(),
                ));
                if let Some(prev_node) = prev {
                    prev_node.as_ref().next.set(next);
                } else {
                    set.imported = next;
                    head_changed = true;
                }
            } else {
                prev = Some(candidate);
            }
            cur = next;
        }
        if head_changed {
            crate::compat::cpp_try!(self.member_templates_.set(&key, &set));
        }
        Ok(())
    }
    pub(in super::super) fn introduce(
        &self,
        target_node: ArenaNode<'a, Binding>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let target = target_node.as_ref();
        let where_ = self.declaration_scope_node(scope);
        let where_ref = where_.as_ref();
        let target_name = target.name.borrow();
        crate::compat::cpp_try!(self.check_template_parameter_name(
            Some(scope.as_ref()),
            target_name,
            location,
        ));
        let entry = target_name.and_then(|name| self.names_.find(where_ref, name));
        if let Some(entry) = entry {
            let value = entry.value.map(ArenaNode::as_ref);
            let ty = entry.r#type.map(ArenaNode::as_ref);
            let same_value = value.is_some_and(|value| value.entity.ptr() == target.entity.ptr());
            let same_type = ty.is_some_and(|ty| ty.entity.ptr() == target.entity.ptr());
            if self.cxx17_.get() && where_ref.kind == ScopeKind::Class {
                if (same_value && value.is_some_and(Binding::introduced_by_using))
                    || (same_type && ty.is_some_and(Binding::introduced_by_using))
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"a using-declaration redeclares a member"),
                    ));
                }
                if target.kind == BindingKind::Function
                    && self.names_.imported_function(where_ref, target)
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"a using-declaration redeclares a member"),
                    ));
                }
            }
            let type_target =
                target.kind == BindingKind::Type || target.kind == BindingKind::TypeAlias;
            if if type_target {
                IsClassTemplate(Some(target)) && value.is_some()
            } else {
                IsClassTemplate(ty)
            } {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"using-declaration conflicts with a class template of the same name",
                    ),
                ));
            }
            if target.kind == BindingKind::Function {
                if value.is_some_and(|value| value.kind != BindingKind::Function) {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"using-declaration conflicts with an earlier declaration"),
                    ));
                }
                let introduced = target.entity.get_as::<FunctionEntity>().must();
                let target_ident = target_name.must();
                let same = if introduced.templated.get() {
                    if let Some(head) = head_ref(introduced) {
                        self.names_.overload(
                            where_ref,
                            target_ident,
                            introduced.signature.ptr(),
                            head.shape.ptr(),
                        )
                    } else {
                        None
                    }
                } else {
                    self.names_.overload(
                        where_ref,
                        target_ident,
                        introduced.signature.ptr(),
                        ptr::null(),
                    )
                };
                if let Some(same) = same {
                    let binding = same.binding.get().must();
                    if binding.entity.ptr() != target.entity.ptr()
                        && binding
                            .entity
                            .get()
                            .must()
                            .owner
                            .get()
                            .is_some_and(|owner| ptr::eq(owner, where_ref))
                    {
                        if where_ref.kind == ScopeKind::Class {
                            return Ok(());
                        }
                        return Err(Self::error(
                            self,
                            location,
                            Message::new(
                                c"using-declaration conflicts with a function of the same signature",
                            ),
                        ));
                    }
                }
            } else if type_target {
                if !same_type
                    && let Some(existing_ty) = ty
                    && (where_ref.kind == ScopeKind::Class
                        || value.is_some_and(|value| !Binding::invisible(value))
                        || !NameLookup::designates_one(existing_ty, target))
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(c"using-declaration conflicts with an earlier declaration"),
                    ));
                }
            } else if !same_value && value.is_some() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"using-declaration conflicts with an earlier declaration"),
                ));
            }
        }
        if where_ref.kind == ScopeKind::Class && target.kind == BindingKind::Function {
            crate::compat::cpp_try!(self.index_member_template(where_ref, target));
        }
        if where_ref.kind == ScopeKind::Class
            && let Some(name) = target_name
        {
            Scope::set_using_members(where_ref, true);
            let id = name.id() as usize;
            if id >= self.using_names_.len() {
                let size = (name.id().wrapping_add(1) as usize)
                    .max(self.using_names_.len().wrapping_mul(2));
                crate::compat::cpp_try!(self.using_names_.resize(size, false));
            }
            self.using_names_.set_bit(id, true);
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            target.kind,
            target_name,
            target_node.get_same_link(|b| &b.entity),
            target.r#type.get(),
        ));
        let binding_ref = binding.as_ref();
        Binding::set_introduced_by_using(binding_ref, true);
        binding_ref.key.set(target.key.get());
        Binding::set_scoped(binding_ref, Binding::scoped(target));
        binding.set_cstr_link(|b| &b.label, target.label.as_cstr().map(BorrowedCStr::new));
        binding.set_link_ref(|b| &b.declaration, target.declaration.get());
        Self::print_in_node(scope, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        Ok(())
    }
}
