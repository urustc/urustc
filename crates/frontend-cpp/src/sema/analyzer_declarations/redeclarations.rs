use super::*;

struct FunctionLookup<'a> {
    where_: ArenaNode<'a, Scope>,
    print: ArenaNode<'a, Scope>,
    invisible: bool,
    name: DeclaredName<'a>,
    templated: bool,
    pattern_member: bool,
    info_type: &'a Type,
    signature: &'a Type,
    previous: Option<ArenaNode<'a, FunctionEntity>>,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn declare_typedef(
        &self,
        name: &DeclaredName<'a>,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        quiet_c_extensions: bool,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        if name.label.is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"invalid typedef name"),
            ));
        }
        let where_ = self.declaration_scope_node(scope);
        let where_ref = where_.as_ref();
        crate::compat::cpp_try!(self.check_template_parameter_name(
            Some(scope.as_ref()),
            name.key,
            location,
        ));
        let mut entity: Option<ArenaNode<'a, Entity>> = None;
        let entry = self.names_.find(where_ref, name.key.must());
        if let Some(entry) = entry {
            if let Some(value) = entry.value
                && !crate::semantic_graph_h::Binding::invisible(&value)
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"typedef-name conflicts with an earlier declaration",
                    ),
                ));
            }
            let mut existing = entry.r#type;
            if self.c_source_.get() && existing.map(|b| b.as_ptr()) == entry.tag.map(|b| b.as_ptr())
            {
                existing = None;
            }
            if let Some(existing) = existing {
                if existing.kind == BindingKind::Namespace
                    || existing.kind == BindingKind::NamespaceAlias
                    || existing
                        .entity
                        .get()
                        .is_some_and(|e| e.kind() == EntityKind::TemplateParameter)
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"typedef-name conflicts with an earlier declaration",
                        ),
                    ));
                }
                let mut replaced = false;
                if crate::compat::cpp_try!(self.binding_type(existing.as_ref(), location))
                    .map_or(ptr::null(), ptr::from_ref)
                    != ptr::from_ref(ty)
                {
                    replaced = self.predeclared_extended_float(existing.as_ref(), where_ref);
                    if !replaced {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"typedef redefinition with a different type",
                            ),
                        ));
                    }
                }
                if where_ref.kind == ScopeKind::Class && existing.kind == BindingKind::TypeAlias {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(c"member typedef redeclared"),
                    ));
                }
                if existing.kind == BindingKind::TypeAlias && !replaced {
                    if self.c_source_.get() {
                        if ty.layout_flags.c_variably_modified() {
                            return Err(Self::error(
                                self,
                                location,
                                super::super::analyzer_h::Message::new(
                                    c"a typedef for a variably modified type cannot be redefined",
                                ),
                            ));
                        }
                        if !quiet_c_extensions {
                            Self::require_c_extension(
                                self,
                                location,
                                super::super::source_language_h::CEdition::C11,
                                c"a repeated typedef declaration requires C11",
                            )?;
                        }
                    }
                    entity = existing.get_same_link(|b| &b.entity);
                }
            }
        }
        let entity = match entity {
            Some(entity) => entity,
            None => crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                EntityKind::Typedef,
                name.key,
                Some(where_),
                Some(ty),
            )),
        };
        if where_ref.kind == ScopeKind::Namespace && !self.block_linkages_.is_empty() {
            crate::compat::cpp_try!(self.agree_block_linkage(
                entity.as_graph_ref(),
                false,
                false,
                location,
            ));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::TypeAlias,
            name.key,
            Some(entity),
            Some(ty),
        ));
        Self::print_in_node(scope, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        Ok(Some(binding))
    }
    pub(in super::super) fn predeclared_extended_float(
        &self,
        existing: &'a Binding,
        where_: &'a Scope,
    ) -> bool {
        if !ptr::eq(where_, self.graph_.global.ptr())
            || !crate::semantic_graph_h::Binding::hidden(existing)
            || existing.kind != BindingKind::TypeAlias
        {
            return false;
        }
        let Some(entity) = existing.entity.get() else {
            return false;
        };
        if entity.kind() != EntityKind::Typedef {
            return false;
        }
        let ty = entity.r#type.get().must();
        if ty.kind != TypeKind::Fundamental {
            return false;
        }
        ty.fundamental.0 >= super::super::fundamental_type_h::FundamentalType::Float16.0
            && ty.fundamental.0 <= super::super::fundamental_type_h::FundamentalType::Float64x.0
    }
    #[cold]
    #[inline(never)]
    pub(in super::super) fn require_definition_types(
        &self,
        ty: &'a Type,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let canonical = ty.canonical_type();
        let params = canonical.param_list();
        for i in 0..=params.len() {
            let part = if i < params.len() {
                params[i]
            } else {
                canonical.element_type().must()
            };
            let cls = ClassOfRef(part);
            if (cls.is_some() && !crate::compat::cpp_try!(self.require_complete(cls)))
                || (self.c_source_.get() && IncompleteCEnum(part))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a parameter or return type of a function definition is incomplete",
                    ),
                ));
            }
        }
        Ok(())
    }
    #[inline(always)]
    pub(in super::super) fn note_user_provided(
        &self,
        function: &'a FunctionEntity,
        initializer: Option<RefNode<'a, Initializer>>,
    ) {
        let owner = function.base.owner.get().must();
        if owner.kind != ScopeKind::Class {
            return;
        }
        let entity = owner.entity.get_as::<ClassEntity>().must();
        entity.not_aggregate.set(
            entity.not_aggregate.get()
                || (function.constructor.get() && function.is_explicit.get()),
        );
        if let Some(init) = initializer
            && (init.kind == InitializerKind::Default || init.kind == InitializerKind::Delete)
        {
            return;
        }
        let mut special = function.constructor.get()
            || function.base.name.get()
                == self
                    .destructor_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref);
        if function.base.name.get() == self.assign_key_.get().map_or(ptr::null(), ptr::from_ref)
            && !function.templated.get()
        {
            let ty = function.base.r#type.get().must();
            if ty.param_count() == 1 && !ty.variadic {
                let mut parameter = ty.param_list()[0];
                if let Some(element) = parameter.referee() {
                    parameter = element;
                }
                special = parameter.unqualified.ptr() == entity.base.r#type.ptr();
            }
        }
        entity.non_pod.set(entity.non_pod.get() || special);
        entity
            .not_aggregate
            .set(entity.not_aggregate.get() || function.constructor.get());
    }
    pub(in super::super) fn c_redeclared_function(
        &self,
        previous: Option<ArenaNode<'a, FunctionEntity>>,
        name: Option<&'a Identifier>,
        where_: &'a Scope,
        info: &DeclaratorInfo<'a>,
        definition: bool,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        if !self.c_source_.get() || where_.kind == ScopeKind::Class {
            return Ok(previous);
        }
        let ty = info.r#type.must();
        if ty.layout_flags.c_variably_modified() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a C function with linkage cannot have variably modified type",
                ),
            ));
        }
        if info.overloadable && ty.c_unprototyped() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"an overloadable function requires a prototype",
                ),
            ));
        }
        let entry = self.names_.find(where_, name.must());
        let Some(functions) = entry.and_then(|entry| entry.functions) else {
            return Ok(previous);
        };
        let binding_node = functions.get_same_link(|f| &f.binding).must();
        let binding = binding_node.as_ref();
        let earlier = binding_node
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        let earlier_ref = earlier.as_ref();
        if info.overloadable || earlier_ref.overloadable().get() || !functions.next.is_null() {
            if let Some(prev) = previous
                && prev.as_ref().overloadable().get() != info.overloadable
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"redeclarations must agree on the overloadable attribute",
                    ),
                ));
            }
            if previous.is_none() && !info.overloadable {
                let mut node = Some(functions);
                while let Some(current) = node {
                    if !current
                        .binding
                        .get()
                        .must()
                        .entity
                        .get_as::<FunctionEntity>()
                        .must()
                        .overloadable()
                        .get()
                    {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"at most one overload may omit the overloadable attribute",
                            ),
                        ));
                    }
                    node = current.get_same_link(|n| &n.next);
                }
            }
            return Ok(previous);
        }
        let earlier_type = earlier_ref.base.r#type.get().must();
        if definition
            && earlier_ref.builtin.get() != BuiltinFunction::None
            && !crate::compat::cpp_try!(self.conversions().c_function_compatible(earlier_type, ty))
        {
            Binding::set_invisible(binding, true);
            return Ok(None);
        }
        if !crate::compat::cpp_try!(self.conversions().c_function_compatible(earlier_type, ty))
            || (definition
                && ty.c_unprototyped()
                && ty.param_count() == 0
                && earlier_type.param_count() != 0)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"conflicting C function declarations"),
            ));
        }
        Ok(Some(earlier))
    }
    pub(super) fn check_function_qualifiers(
        &self,
        where_: &'a Scope,
        key: Option<&'a Identifier>,
        canonical: &'a Type,
        s: &Specifiers<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if self.c_source_.get() && s.is_register {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"register storage on a function declaration",
                ),
            ));
        }
        if s.c_auto_storage {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"auto on a C function declaration"),
            ));
        }
        if self.c_source_.get() && s.is_constexpr {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"constexpr requires an object definition in C",
                ),
            ));
        }
        let key_ptr = key.map_or(ptr::null(), ptr::from_ref);
        let ctor_ptr = self
            .constructor_key_
            .get()
            .map_or(ptr::null(), ptr::from_ref);
        let dtor_ptr = self
            .destructor_key_
            .get()
            .map_or(ptr::null(), ptr::from_ref);
        if canonical.r#ref != RefQualifier::None
            && (where_.kind != ScopeKind::Class
                || s.is_static
                || key_ptr == ctor_ptr
                || key_ptr == dtor_ptr)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a ref-qualifier on a function that is not a non-static member function",
                ),
            ));
        }
        if canonical.function_cv != 0
            && (where_.kind != ScopeKind::Class
                || s.is_static
                || key_ptr == ctor_ptr
                || key_ptr == dtor_ptr)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a cv-qualifier on a function that is not a non-static member function",
                ),
            ));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn implicit_c_function(
        &self,
        name: RefNode<'a, Name>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        let (specifiers, info) = self.implicit_c_prototype(name)?;
        Ok(crate::compat::cpp_try!(self.declare_function(
            &specifiers,
            &info,
            scope,
            false,
            name.location,
            false,
        ))
        .map(|(binding, _)| binding))
    }
    #[inline(always)]
    pub(super) fn binding_with_function(
        &self,
        binding: Option<ArenaNode<'a, Binding>>,
    ) -> Option<(ArenaNode<'a, Binding>, ArenaNode<'a, FunctionEntity>)> {
        binding.map(|binding| {
            let function = binding
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            (binding, function)
        })
    }
    #[inline(never)]
    pub(in super::super) fn declare_function(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        definition: bool,
        location: u32,
        deleted: bool,
    ) -> Result<Option<BoundFunction<'a>>, AnalyzerFailure> {
        crate::compat::cpp_try!(
            self.check_function_specifiers(s, info, scope, definition, location)
        );
        if s.is_constexpr
            && !self.cxx14_.get()
            && !s.is_static
            && !s.is_friend
            && info.r#type.must().kind == TypeKind::Function
            && info.r#type.must().function_cv & kConst == 0
        {
            let owner = if let Some(qualifier) = info.qualifier {
                qualifier.as_ref()
            } else {
                self.declaration_scope(scope.as_ref())
            };
            let kind = info.name.must().get().last_component().kind;
            let key = if owner.kind == ScopeKind::Class {
                crate::compat::cpp_try!(self.declared_name(info.name.must().get(), owner)).key
            } else {
                None
            };
            if let Some(key) = key
                && kind != NameComponentKind::Destructor
                && ptr::from_ref(key)
                    != self
                        .constructor_key_
                        .get()
                        .map_or(ptr::null(), ptr::from_ref)
            {
                let mut adjusted = *info;
                let ty: &'a Type = info.r#type.must();
                adjusted.r#type = Some(crate::compat::cpp_try!(self.types_.function(
                    ty.element_type().must(),
                    ty.param_list(),
                    ty.variadic,
                    ty.function_cv | kConst,
                    ty.r#ref,
                )));
                let declared = if let Some(qualifier) = info.qualifier {
                    self.names_.overload(
                        qualifier.as_ref(),
                        key,
                        crate::compat::cpp_try!(self.signature_of(adjusted.r#type.must())),
                        ptr::null(),
                    )
                } else {
                    None
                };
                if info.qualifier.is_none()
                    || declared.is_some_and(|declared| {
                        !declared
                            .binding
                            .get()
                            .must()
                            .entity
                            .get_as::<FunctionEntity>()
                            .must()
                            .is_static
                            .get()
                    })
                {
                    return self
                        .declare_function(s, &adjusted, scope, definition, location, deleted);
                }
            }
        }
        if self.explicit_specialization_.get()
            && info.qualifier.is_some()
            && Self::templated_class(info.qualifier.map(ArenaNode::as_ref))
            && scope.kind == ScopeKind::TemplateParameters
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
        {
            self.explicit_specialization_.set(false);
        }
        if self.explicit_specialization_.get()
            && !s.is_friend
            && scope.kind == ScopeKind::TemplateParameters
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && !self.template_entities_.is_empty()
        {
            return Ok(self.binding_with_function(crate::compat::cpp_try!(
                self.member_template_specialization(info, scope, definition, location)
            )));
        }
        if self.explicit_specialization_.get() && !s.is_friend {
            return Ok(self.binding_with_function(crate::compat::cpp_try!(
                self.explicit_function_specialization(
                    s, info, scope, definition, location, deleted
                )
            )));
        }
        crate::compat::cpp_try!(
            self.check_friend_function_defaults(s, info, scope, definition, location, deleted)
        );
        let mut where_ = self.declaration_scope_node(scope);
        let mut print = scope;
        if self.c_source_.get() && where_.kind == ScopeKind::Block && s.is_static {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a block-scope C function declaration cannot be static",
                ),
            ));
        }
        let qualified = info.qualifier.is_some();
        let mut invisible = false;
        let mut pattern_friend = false;
        let mut befriending: Option<GraphRef<'a, ClassEntity>> = None;
        let friend_block = if s.is_friend {
            LocalFriendBlock(Some(where_))
        } else {
            None
        };
        if s.is_friend && (definition || deleted) && (qualified || friend_block.is_some()) {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a friend definition requires an unqualified name in a non-local class",
                ),
            ));
        }
        if qualified && s.is_friend {
            return self.qualified_friend(s, info, scope, location);
        }
        if qualified {
            where_ = crate::compat::cpp_try!(self.declarator_target(
                info.name.map(RefNode::get),
                info.qualifier,
                scope,
                location,
            ));
            print = where_;
        } else if s.is_friend {
            if where_.kind != ScopeKind::Class {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"friend declaration outside a class"),
                ));
            }
            if info.name.must().get().last_component().has_arguments {
                return Ok(self.binding_with_function(crate::compat::cpp_try!(
                    self.friend_specialization(info, scope, location)
                )));
            }
            befriending = where_
                .as_ref()
                .entity
                .handle()
                .map(|e| e.cast::<ClassEntity>());
            pattern_friend = Self::templated_class(Some(where_.as_ref()));
            where_ = if let Some(block) = friend_block {
                block
            } else {
                Self::enclosing_namespace_node(where_)
            };
            print = where_;
            invisible = true;
        }
        let lookup = crate::compat::cpp_try!(self.lookup_declared_function(
            (s, info),
            scope,
            (where_, print),
            (qualified, pattern_friend, invisible),
            definition,
            location
        ));
        let declared = crate::compat::cpp_try!(self.declare_function_entity(
            &lookup,
            (s, info),
            scope,
            friend_block,
            (definition, deleted),
            location
        ));
        self.bind_declared_function(
            &lookup,
            declared,
            (s, info),
            scope,
            (befriending, pattern_friend),
            (definition, deleted, location),
        )
    }

    fn bind_declared_function(
        &self,
        lookup: &FunctionLookup<'a>,
        (function, first): (ArenaNode<'a, FunctionEntity>, bool),
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        scope: ArenaNode<'a, Scope>,
        (befriending, pattern_friend): (Option<GraphRef<'a, ClassEntity>>, bool),
        (definition, deleted, location): (bool, bool, u32),
    ) -> Result<Option<BoundFunction<'a>>, AnalyzerFailure> {
        let FunctionLookup {
            where_,
            print,
            invisible,
            name,
            templated,
            pattern_member,
            info_type,
            ..
        } = *lookup;
        let function_ref = function.as_ref();
        if self.cxx20_.get() {
            let constraint_info = super::super::function_constraints_cpp::ConstraintDeclarator {
                r#type: info_type,
                parameters: info.parameters.map(RefNode::get),
                after: info.after.must(),
                function_suffix: info.function_suffix.map(RefNode::get),
            };
            crate::compat::cpp_try!(self.attach_function_constraint(
                function,
                &constraint_info,
                befriending.map(GraphRef::get),
            ));
        }
        let was_defined = function_ref.defined.get();
        if self.c_source_.get() && where_.kind == ScopeKind::Namespace {
            self.note_c_inline_declaration(function_ref, s, definition, location)?;
        }
        function_ref
            .is_inline
            .set(function_ref.is_inline.get() || s.is_inline || s.is_constexpr);
        function_ref
            .defined
            .set(function_ref.defined.get() || definition || deleted);
        function_ref
            .deleted
            .set(function_ref.deleted.get() || deleted);
        if self.semantic() && self.template_depth_.get() == 0 && !templated {
            if !first && definition {
                crate::compat::cpp_try!(self.virtual_definition(function_ref, location));
            }
            crate::compat::cpp_try!(self.virtual_declaration(function, s, info, first, location));
            if function_ref.is_virtual.get() && function_ref.placeholder_result.get() {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a virtual function with a placeholder return type",
                    ),
                ));
            }
            let canonical = info_type.canonical_type();
            crate::compat::cpp_try!(self.check_abstract_object(canonical.element_type(), location));
            for &param in canonical.param_list() {
                crate::compat::cpp_try!(self.check_abstract_object(Some(param), location));
            }
        }
        if let Some(befriending) = befriending {
            crate::compat::cpp_try!(Self::befriend_function(self, function, befriending));
        }
        if self.semantic() && (self.template_depth_.get() == 0 || templated) {
            crate::compat::cpp_try!(self.check_operator_declaration(
                function_ref,
                location,
                info.parameters,
            ));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            name.key,
            Some(function.upcast()),
            Some(info_type),
        ));
        let binding_ref = binding.as_ref();
        if self.c_source_.get() {
            binding.set_link_ref(|b| &b.r#type, function_ref.base.r#type.get());
        }
        binding.set_cstr_link(|b| &b.label, name.label);
        crate::semantic_graph_h::Binding::set_invisible(binding_ref, invisible);
        Self::print_in_node(print, binding);
        if pattern_friend {
            binding.set_same_link(|b| &b.declared_in, Some(where_));
        } else {
            crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
            if first && templated && Scope::using_members(where_.as_ref()) {
                crate::compat::cpp_try!(self.index_member_template(where_.as_ref(), binding_ref));
            }
        }
        if invisible
            && let Some(befriending) = befriending
            && !pattern_friend
        {
            crate::compat::cpp_try!(
                self.names_
                    .befriend(befriending.scope.get().must(), binding,)
            );
        }
        let keep_definition = was_defined && !definition && (templated || pattern_member);
        if let Some(params) = info.parameters
            && !keep_definition
        {
            function.set_link_ref_node(|f| &f.parameters, Some(params));
        }
        if (templated && (first || definition)) || (pattern_member && definition) {
            function.set_same_link(|f| &f.template_parameters, Some(scope));
        }
        if self.semantic()
            && self.template_depth_.get() == 0
            && let Some(params) = info.parameters
        {
            let saved = self.default_argument_scope_.get();
            let after = info.after.must();
            self.default_argument_scope_.set(Some(after.as_ref()));
            crate::compat::cpp_try!(self.record_default_arguments(function, params.get(), after));
            self.default_argument_scope_.set(saved);
            if !first {
                crate::compat::cpp_try!(
                    self.note_added_default_arguments(function_ref, params.get())
                );
            }
        } else if self.semantic()
            && templated
            && let Some(params) = info.parameters
        {
            crate::compat::cpp_try!(
                self.record_template_default_arguments(function, params, scope)
            );
        }
        if self.semantic()
            && self.template_depth_.get() != 0
            && let Some(params) = info.parameters
        {
            crate::compat::cpp_try!(self.default_argument_names(
                Some(function),
                params,
                info.after,
            ));
        }
        self.redeclared_.set(!first);
        Ok(Some((binding, function)))
    }

    fn declare_function_entity(
        &self,
        lookup: &FunctionLookup<'a>,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        scope: ArenaNode<'a, Scope>,
        friend_block: Option<ArenaNode<'a, Scope>>,
        (definition, deleted): (bool, bool),
        location: u32,
    ) -> Result<(ArenaNode<'a, FunctionEntity>, bool), AnalyzerFailure> {
        let FunctionLookup {
            where_,
            name,
            templated,
            pattern_member,
            info_type,
            signature,
            previous: mut function,
            ..
        } = *lookup;
        if self.c_language_.get()
            && !info.overloadable
            && !templated
            && (!s.is_static || self.c_source_.get())
            && where_.kind == ScopeKind::Namespace
        {
            let index = self
                .c_function_index_
                .find(name.key.map_or(ptr::null(), ptr::from_ref).cast());
            if index != PointerMap::kMissing {
                let earlier = self.c_functions_.at(index as usize);
                let earlier_type = earlier.as_ref().base.r#type.get().must();
                if (!ptr::eq(
                    crate::compat::cpp_try!(self.signature_of(earlier_type)),
                    signature,
                ) && !(self.c_source_.get()
                    && (function.is_some_and(|f| ptr::eq(f.as_ptr(), earlier.as_ptr()))
                        || crate::compat::cpp_try!(
                            self.conversions()
                                .c_function_compatible(earlier_type, info_type)
                        ))))
                    || function.is_some_and(|f| !ptr::eq(f.as_ptr(), earlier.as_ptr()))
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"conflicting declaration of a C-linkage function",
                        ),
                    ));
                }
                function = Some(earlier);
            }
        }
        if friend_block.is_some() && s.is_friend && function.is_none() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a local class's friend names no function declared in its innermost block",
                ),
            ));
        }
        let mut first = false;
        self.check_function_qualifiers(
            where_.as_ref(),
            name.key,
            info_type.canonical_type(),
            s,
            location,
        )?;
        if function.is_none() && where_.kind == ScopeKind::Class && !templated {
            crate::compat::cpp_try!(self.check_member_overload(
                where_.as_ref(),
                name.key.must(),
                info_type,
                s.is_static,
                location,
            ));
        }
        if ptr::eq(where_.as_ptr(), self.graph_.global.ptr())
            && !templated
            && !self.c_freestanding_.get()
            && let Some(key) = name.key
            && key.spelling_cstr().to_bytes() == b"main"
        {
            self.check_main(s, || info_type, definition, location)?;
        }
        let function = if let Some(existing) = function {
            if self.c_source_.get()
                && where_.kind == ScopeKind::Namespace
                && !self.c_function_linkages_.is_empty()
            {
                self.note_c_function_linkage(existing, info_type, definition, location)?;
            }
            crate::compat::cpp_try!(self.redeclare_function(
                existing,
                s,
                info,
                (scope, where_.as_ref()),
                FunctionDefinition {
                    definition,
                    deleted,
                    exceptions: self.template_depth_.get() == 0 || pattern_member || templated
                },
                location,
            ));
            existing
        } else {
            first = true;
            crate::compat::cpp_try!(self.new_function(
                (s, info),
                &name,
                (scope, where_),
                signature,
                templated,
                location,
            ))
        };
        let function_ref = function.as_ref();
        if self.c_source_.get() && where_.kind == ScopeKind::Block {
            self.note_c_function_linkage(function, info_type, false, location)?;
        }
        if function_ref.c_linkage.get()
            && !function_ref.overloadable().get()
            && !function_ref.internal_linkage.get()
            && self
                .c_function_index_
                .find(name.key.map_or(ptr::null(), ptr::from_ref).cast())
                == PointerMap::kMissing
        {
            crate::compat::cpp_try!(self.c_function_index_.set(
                name.key.map_or(ptr::null(), ptr::from_ref).cast(),
                self.c_functions_.len() as u32,
            ));
            let target = if self.c_source_.get()
                && let Some(denoted) = function.get_same_link(|f| &f.denotes)
            {
                denoted
            } else {
                function
            };
            self.c_functions_.push(target)?;
        }
        if (pattern_member || (templated && !first)) && HasDefaultArgument(info.parameters) {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(if pattern_member {
                    c"a default argument added outside the class template"
                } else {
                    c"a default argument added by a later declaration of a function template"
                }),
            ));
        }
        if templated && first {
            let template_list = self.template_list_.get().must();
            let template_scope = self.template_scope_.get().must();
            let head = {
                let entities = SwapTemplateEntities::new(&self.template_entities_);
                crate::compat::cpp_try!(self.template_head(
                    template_list.get(),
                    template_scope,
                    &entities.entities,
                ))
            };
            let shape =
                crate::compat::cpp_try!(self.template_shape(head.as_ref().parameter_list()));
            head.set_link_ref(|h| &h.shape, Some(shape));
            let templ = crate::compat::cpp_try!(self.function_template_facts(function));
            templ.set_same_link(|f| &f.head, Some(head));
            if let Some(suffix) = info.function_suffix {
                for qualifier in suffix.qualifiers.as_slice() {
                    if qualifier.kind == FunctionQualifierKind::TrailingReturn {
                        templ.as_ref().trailing_result.set(true);
                    }
                }
            }
        } else if templated {
            crate::compat::cpp_try!(self.merge_template_head(
                head_ref(function_ref).must(),
                self.template_list_.get().must().get(),
                self.template_scope_.get().must(),
                location,
            ));
        }

        Ok((function, first))
    }

    fn lookup_declared_function(
        &self,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        scope: ArenaNode<'a, Scope>,
        (mut where_, mut print): (ArenaNode<'a, Scope>, ArenaNode<'a, Scope>),
        (qualified, pattern_friend, mut invisible): (bool, bool, bool),
        definition: bool,
        location: u32,
    ) -> Result<FunctionLookup<'a>, AnalyzerFailure> {
        if qualified && s.is_static && where_.kind == ScopeKind::Class {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"static on a member function's declaration outside its class",
                ),
            ));
        }
        let name =
            crate::compat::cpp_try!(self.declared_name(info.name.must().get(), where_.as_ref()));
        if !qualified && !s.is_friend {
            crate::compat::cpp_try!(self.check_template_parameter_name(
                Some(scope.as_ref()),
                name.key,
                location,
            ));
        }
        if name.kind == NameComponentKind::Conversion && s.r#type.is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"a conversion function with a return type"),
            ));
        }
        if qualified {
            crate::compat::cpp_try!(self.implicit_members_for(where_.as_ref(), name.key));
        }
        let pattern_member = qualified
            && Self::templated_class(info.qualifier.map(ArenaNode::as_ref))
            && !Self::MemberTemplateLists(
                info.qualifier.map(ArenaNode::as_ref),
                Some(scope.as_ref()),
            );
        let templated = scope.kind == ScopeKind::TemplateParameters
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && !pattern_member;
        let info_type = info.r#type.must();
        if self.dependent_type(info_type) {
            let mut packs = super::super::template_records_h::PackList::new();
            let params = info_type.param_list();
            let mut i = 0;
            while i < params.len() && packs.is_empty() {
                let parameter = params[i];
                if parameter.kind != TypeKind::Expansion && self.dependent_type(parameter) {
                    crate::compat::cpp_try!(Self::unexpanded_packs(
                        Some(parameter),
                        super::super::template_packs_h::kAnyDepth,
                        &mut packs,
                        None,
                        false,
                    ));
                }
                i += 1;
            }
            if packs.is_empty()
                && let Some(element) = info_type.element_type()
                && self.dependent_type(element)
            {
                crate::compat::cpp_try!(Self::unexpanded_packs(
                    Some(element),
                    super::super::template_packs_h::kAnyDepth,
                    &mut packs,
                    None,
                    false,
                ));
            }
            if !packs.is_empty() {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a function declaration names a parameter pack it does not expand",
                    ),
                ));
            }
        }
        if (s.is_virtual || info.virt_suffix.is_some())
            && (templated || where_.kind != ScopeKind::Class || qualified || s.is_friend)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"virtual specifiers require a non-template member declaration",
                ),
            ));
        }
        if templated
            && name.key.map_or(ptr::null(), ptr::from_ref)
                == self
                    .destructor_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref)
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"a destructor declared as a template"),
            ));
        }
        let signature = if templated || name.kind == NameComponentKind::Conversion {
            crate::compat::cpp_try!(self.declared_type(info_type))
        } else {
            crate::compat::cpp_try!(self.signature_of(info_type))
        };
        let mut function = if pattern_friend {
            None
        } else {
            crate::compat::cpp_try!(self.earlier_function(
                &name,
                where_,
                signature,
                templated,
                &mut invisible,
                info,
            ))
        };
        if qualified && let Some(found) = function {
            where_ = found.get_same_link(|f| &f.base.owner).must();
            print = where_;
        }
        function = crate::compat::cpp_try!(self.c_redeclared_function(
            function,
            name.key,
            where_.as_ref(),
            info,
            definition,
            location,
        ));

        Ok(FunctionLookup {
            where_,
            print,
            invisible,
            name,
            templated,
            pattern_member,
            info_type,
            signature,
            previous: function,
        })
    }

    fn check_friend_function_defaults(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        definition: bool,
        location: u32,
        deleted: bool,
    ) -> Result<(), AnalyzerFailure> {
        if s.is_friend && info.parameters.is_some_and(|p| p.has_defaults) && !definition && !deleted
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a friend supplying defaults must be a definition",
                ),
            ));
        }
        if s.is_friend
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && let Some(template_list) = self.template_list_.get()
            && !definition
            && !deleted
        {
            for parameter in template_list.get().parameters.as_slice() {
                if let Some(parameter) = parameter.get()
                    && (!parameter.default_type.is_null() || !parameter.default_value.is_null())
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a friend template supplying defaults must be a definition",
                        ),
                    ));
                }
            }
        }
        if s.is_friend
            && info.name.must().get().last_component().has_arguments
            && (s.is_inline || HasDefaultArgument(info.parameters))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a default argument or inline in a friend declaration of a specialization",
                ),
            ));
        }

        Ok(())
    }

    fn check_function_specifiers(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        definition: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if s.is_constinit {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"__constinit on a function declaration"),
            ));
        }
        if s.is_consteval
            && let Some(info_name) = info.name
        {
            let last = info_name.get().last_component();
            if last.kind == super::super::ast_names_h::NameComponentKind::Destructor
                || (last.kind == super::super::ast_names_h::NameComponentKind::Operator
                    && matches!(
                        last.op,
                        super::super::token_kind_h::TokenKind::KW_NEW
                            | super::super::token_kind_h::TokenKind::KW_DELETE
                    ))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a destructor or allocation function cannot be consteval",
                    ),
                ));
            }
        }
        if self.c_source_.get()
            && let Some(parameters) = info.parameters
            && parameters.c_identifier_list
            && !definition
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"C identifier-list parameters require a function definition",
                ),
            ));
        }
        if s.is_explicit {
            let home = self.declaration_scope(scope.as_ref());
            if info.qualifier.is_some()
                || s.is_friend
                || home.kind != ScopeKind::Class
                || (info.name.must().get().last_component().kind != NameComponentKind::Conversion
                    && crate::compat::cpp_try!(self.declared_name(info.name.must().get(), home))
                        .key
                        .map_or(ptr::null(), ptr::from_ref)
                        != self
                            .constructor_key_
                            .get()
                            .map_or(ptr::null(), ptr::from_ref))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"explicit requires a constructor or conversion declaration inside its class",
                    ),
                ));
            }
        }

        Ok(())
    }

    pub(in super::super) fn qualified_friend(
        &self,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<BoundFunction<'a>>, AnalyzerFailure> {
        let where_node = self.declaration_scope_node(scope);
        let where_ = where_node.as_ref();
        let Some(where_entity) = where_.entity.handle() else {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"friend declaration outside a class"),
            ));
        };
        if where_.kind != ScopeKind::Class {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"friend declaration outside a class"),
            ));
        }
        if Self::templated_class(Some(where_))
            || info.name.must().get().last_component().has_arguments
        {
            return Ok(self.binding_with_function(crate::compat::cpp_try!(
                self.friend_specialization(info, scope, location)
            )));
        }
        let qualifier = info.qualifier.must();
        let name =
            crate::compat::cpp_try!(self.declared_name(info.name.must().get(), qualifier.as_ref()));
        crate::compat::cpp_try!(self.implicit_members_for(qualifier.as_ref(), name.key));
        let friend_template = scope.kind == ScopeKind::TemplateParameters
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(ts.as_ptr(), scope.as_ptr()))
            && !(Self::templated_class(Some(qualifier.as_ref()))
                && !Self::MemberTemplateLists(Some(qualifier.as_ref()), Some(scope.as_ref())));
        let info_type = info.r#type.must();
        let same = if friend_template {
            let ty = crate::compat::cpp_try!(self.declared_type(info_type));
            let shape = {
                let entities = SwapTemplateEntities::new(&self.template_entities_);
                crate::compat::cpp_try!(self.template_shape(
                    crate::compat::arena_h::arena_nodes_as_refs(&entities.entities),
                ))
            };
            self.names_
                .overload(qualifier.as_ref(), name.key.must(), ty, shape)
        } else {
            let sig = crate::compat::cpp_try!(self.signature_of(info_type));
            self.names_
                .overload(qualifier.as_ref(), name.key.must(), sig, ptr::null())
        };
        let Some(same) = same.filter(|same| {
            same.binding.get().must().entity.get().must().owner.ptr() == qualifier.as_ptr()
        }) else {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a qualified friend declaration names no declared function",
                ),
            ));
        };
        let binding_node = same.get_same_link(|s| &s.binding).must();
        let function = binding_node
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        if function.as_ref().friend_defaults.get() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a friend supplying defaults is not the only declaration",
                ),
            ));
        }
        crate::compat::cpp_try!(Self::befriend_function(
            self,
            function,
            where_entity.cast::<ClassEntity>(),
        ));
        if self.semantic() && self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(self.virtual_declaration(function, s, info, false, location));
        }
        Ok(Some((binding_node, function)))
    }
    pub(super) fn earlier_inline_function(
        &self,
        name: &DeclaredName<'a>,
        scope: ArenaNode<'a, Scope>,
        signature: &'a Type,
        templated: bool,
        info: &DeclaratorInfo<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let found = crate::compat::cpp_try!(self.names_.qualified(
            scope.as_ref(),
            name.key.must(),
            super::super::lookup_h::LookupFilter::Ordinary,
        ));
        let shape = if templated {
            let entities = SwapTemplateEntities::new(&self.template_entities_);
            Some(crate::compat::cpp_try!(self.template_shape(
                crate::compat::arena_h::arena_nodes_as_refs(&entities.entities),
            )))
        } else {
            None
        };
        let shape_ptr = shape.map_or(ptr::null(), ptr::from_ref);
        let constraint_info = super::super::function_constraints_cpp::ConstraintDeclarator {
            r#type: info.r#type.must(),
            parameters: info.parameters.map(RefNode::get),
            after: info.after.must(),
            function_suffix: info.function_suffix.map(RefNode::get),
        };
        let mut result: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut entry = found.functions;
        while let Some(current) = entry {
            let candidate = current
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let candidate_ref = candidate.as_ref();
            if candidate_ref.signature.ptr().cast_const() == ptr::from_ref(signature)
                && candidate_ref.templated.get() == templated
                && (!templated
                    || head_ref(candidate_ref).must().shape.ptr().cast_const() == shape_ptr)
            {
                let mut owner = candidate_ref.base.owner.get().must();
                while !ptr::eq(owner, scope.as_ref())
                    && owner.kind == ScopeKind::Namespace
                    && owner
                        .entity
                        .get_as::<NamespaceEntity>()
                        .must()
                        .is_inline
                        .get()
                {
                    owner = owner.parent.get().must();
                }
                if ptr::eq(owner, scope.as_ref())
                    && (!self.cxx20_.get()
                        || crate::compat::cpp_try!(self.equivalent_function_constraints(
                            candidate_ref,
                            templated,
                            &constraint_info,
                        )))
                {
                    if let Some(prev) = result
                        && !ptr::eq(prev.as_ptr(), candidate.as_ptr())
                    {
                        return Err(Self::error(
                            self,
                            info.location,
                            super::super::analyzer_h::Message::new(
                                c"ambiguous qualified definition in inline namespaces",
                            ),
                        ));
                    }
                    result = Some(candidate);
                }
            }
            entry = current.get_same_link(|n| &n.next);
        }
        Ok(result)
    }
    pub(in super::super) fn earlier_function(
        &self,
        name: &DeclaredName<'a>,
        where_: ArenaNode<'a, Scope>,
        signature: &'a Type,
        templated: bool,
        invisible: &mut bool,
        info: &DeclaratorInfo<'a>,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, AnalyzerFailure> {
        let where_ref = where_.as_ref();
        let location = info.location;
        let mut function: Option<ArenaNode<'a, FunctionEntity>> = None;
        let name_key = name.key.must();
        if ptr::eq(where_.as_ptr(), self.graph_.global.ptr()) && !templated {
            crate::compat::cpp_try!(self.builtin_function(name_key));
        }
        let entry = self.names_.find(where_ref, name_key);
        if let Some(entry) = entry {
            let et = entry.r#type;
            let ev = entry.value;
            let dependent_member = et
                .is_some_and(|et| super::super::template_records_h::IsDependentMember(et.as_ref()));
            if let Some(ev) = ev
                && ev.kind != BindingKind::Function
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"function conflicts with an earlier declaration",
                    ),
                ));
            }
            if let Some(et) = et
                && (et.kind != BindingKind::Type || IsClassTemplate(Some(et.as_ref())))
                && !dependent_member
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"function conflicts with an earlier declaration",
                    ),
                ));
            }
            if let Some(et) = et
                && et.entity.get().must().kind() == EntityKind::TemplateParameter
                && !dependent_member
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"function conflicts with a template parameter",
                    ),
                ));
            }
            let shape = if templated {
                let entities = SwapTemplateEntities::new(&self.template_entities_);
                Some(crate::compat::cpp_try!(self.template_shape(
                    crate::compat::arena_h::arena_nodes_as_refs(&entities.entities),
                )))
            } else {
                None
            };
            let shape_ptr = shape.map_or(ptr::null(), ptr::from_ref);
            let mut same = self
                .names_
                .overload(where_ref, name_key, signature, shape_ptr);
            if let Some(primary) = same
                && self.cxx20_.get()
            {
                let constraint_info =
                    super::super::function_constraints_cpp::ConstraintDeclarator {
                        r#type: info.r#type.must(),
                        parameters: info.parameters.map(RefNode::get),
                        after: info.after.must(),
                        function_suffix: info.function_suffix.map(RefNode::get),
                    };
                if !crate::compat::cpp_try!(
                    self.equivalent_function_constraints(
                        primary
                            .as_ref()
                            .binding
                            .get()
                            .must()
                            .entity
                            .get_as::<FunctionEntity>()
                            .must(),
                        templated,
                        &constraint_info,
                    )
                ) {
                    let variants = self
                        .names_
                        .overload_variants(where_ref, name_key, signature, shape_ptr);
                    same = match variants {
                        None => None,
                        Some(variants) => {
                            crate::compat::cpp_try!(self.constrained_overload_variant(
                                primary,
                                Some(variants.as_ref()),
                                where_ref,
                                templated,
                                &constraint_info,
                            ))
                        }
                    };
                }
            }
            if same.is_none() && templated && Scope::using_members(where_ref) {
                let parameters =
                    if name.kind == super::super::ast_names_h::NameComponentKind::Conversion {
                        signature
                    } else {
                        crate::compat::cpp_try!(self.signature_of(signature))
                    };
                crate::compat::cpp_try!(self.hide_imported_member_templates(
                    where_ref,
                    name_key,
                    Some(parameters),
                    shape,
                ));
            }
            if let Some(same) = same {
                let same_binding_node = same.get_same_link(|n| &n.binding).must();
                let same_binding = same_binding_node.as_ref();
                let same_entity = same_binding_node.get_same_link(|b| &b.entity).must();
                if same_entity.owner.ptr() != where_.as_ptr() {
                    if where_ref.kind != ScopeKind::Class {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"function conflicts with a using-declaration",
                            ),
                        ));
                    }
                    crate::compat::cpp_try!(self.names_.remove_function(
                        where_ref,
                        name_key,
                        same_entity.as_graph_ref(),
                    ));
                } else {
                    function = Some(same_entity.cast::<FunctionEntity>());
                    *invisible =
                        *invisible && crate::semantic_graph_h::Binding::invisible(same_binding);
                }
            }
        }
        if function.is_none()
            && info.qualifier.is_some()
            && where_ref.kind == ScopeKind::Namespace
            && !where_ref
                .entity
                .get_as::<NamespaceEntity>()
                .must()
                .inline_members
                .is_null()
        {
            return self.earlier_inline_function(name, where_, signature, templated, info);
        }
        Ok(function)
    }
    pub(in super::super) fn redeclare_function(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        (scope, where_): (ArenaNode<'a, Scope>, &'a Scope),
        FunctionDefinition {
            definition,
            deleted,
            exceptions,
        }: FunctionDefinition,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let info_type = info.r#type.must();
        if function_ref.friend_defaults.get()
            || function_ref
                .denotes
                .get()
                .is_some_and(|d| d.friend_defaults.get())
            || (s.is_friend && info.parameters.is_some_and(|p| p.has_defaults))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a friend supplying defaults is not the only declaration",
                ),
            ));
        }
        let prior_result = self
            .declared_type(function_ref.base.r#type.get().must())?
            .element_type()
            .must();
        let new_result = self.declared_type(info_type)?.element_type().must();
        if (!ptr::eq(prior_result, new_result)
            && !(self.c_source_.get()
                && self
                    .conversions()
                    .c_type_compatible(prior_result, new_result, false)?))
            || function_ref.placeholder_result.get() != self.holds_auto(info_type.element_type())
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"functions that differ only in their return type",
                ),
            ));
        }
        if where_.kind == ScopeKind::Class && info.qualifier.is_none() && !s.is_friend {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"member function redeclared in its class"),
            ));
        }
        if deleted {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"deleted definition of a function declared before",
                ),
            ));
        }
        if definition && function_ref.defined.get() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"redefinition of a function"),
            ));
        }
        if s.is_static
            && where_.kind == ScopeKind::Namespace
            && !function_ref.internal_linkage.get()
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"a static declaration of a function declared with external linkage",
                ),
            ));
        }
        let builtin = function_ref.builtin.get() != BuiltinFunction::None;
        if where_.kind == ScopeKind::Namespace
            && info.qualifier.is_none()
            && !function_ref.implicit.get()
            && !builtin
            && function_ref.c_linkage.get() != self.c_language_.get()
        {
            crate::compat::cpp_try!(Self::agree_language_linkage(
                self,
                function_ref.c_linkage.get(),
                location,
            ));
        }
        function_ref
            .overloadable()
            .set(function_ref.overloadable().get() || info.overloadable);
        if (function_ref.is_constexpr.get() != s.is_constexpr
            || function_ref.is_consteval().get() != s.is_consteval)
            && !function_ref.implicit.get()
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"declarations of a function that disagree on constexpr",
                ),
            ));
        }
        let implicit_allocation = function_ref.allocation.get() != AllocationRole::None
            && function_ref.parameters.is_null();
        let after = info.after.unwrap_or(scope);
        if exceptions && !function_ref.implicit.get() && !builtin && !implicit_allocation {
            crate::compat::cpp_try!(self.check_redeclared_exceptions(
                function_ref,
                info,
                after,
                location
            ));
        } else if implicit_allocation
            && let Some(function_suffix) = info.function_suffix
            && self.template_depth_.get() == 0
        {
            for q in function_suffix.get().qualifiers.as_slice() {
                if q.kind == FunctionQualifierKind::Throw {
                    for syntax in q.throw_types.as_slice() {
                        let syntax = syntax.get().must();
                        if let Some(ty) = crate::compat::cpp_try!(self.type_id(syntax.get(), after))
                        {
                            let adjusted =
                                crate::compat::cpp_try!(Self::AdjustedThrowType(self.types_, ty));
                            crate::compat::cpp_try!(
                                self.check_complete_throw_type(adjusted, syntax.location)
                            );
                        }
                    }
                }
            }
        }
        if let Some(asm_label) = info.asm_label
            && self
                .graph_
                .asm_label_cstr(function.as_ptr().cast())
                .is_none()
        {
            crate::compat::cpp_try!(
                self.graph_
                    .set_asm_label(function.as_ptr().cast(), asm_label)
            );
        }
        if definition
            && function_ref.templated.get()
            && !ptr::eq(info_type, function_ref.base.r#type.ptr())
        {
            crate::compat::cpp_try!(self.function_template_facts(function))
                .set_link_ref(|f| &f.definition_type, Some(info_type));
        }
        if self.c_source_.get() && !ptr::eq(function_ref.base.r#type.ptr().cast_const(), info_type)
        {
            let prior_ty = function_ref.base.r#type.get().must();
            let composite = self.conversions().c_composite_type(prior_ty, info_type)?;
            if !ptr::eq(composite, prior_ty) {
                self.check_startup_redeclaration(function_ref, composite, location)?;
                function.set_link_ref(|f| &f.base.r#type, Some(composite));
            }
        }
        Ok(())
    }
    #[inline(never)]
    fn set_function_receiver(
        &self,
        f_ref: &FunctionEntity,
        s: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        name: &DeclaredName<'a>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let explicit = info.parameters.is_some_and(|p| p.explicit_object);
        if explicit {
            let ty = info.r#type.must().canonical_type();
            if !f_ref.member.get()
                || s.is_static
                || s.is_virtual
                || ty.function_cv != 0
                || ty.r#ref != RefQualifier::None
                || name
                    .key
                    .is_some_and(|key| std::ptr::eq(key, self.constructor_key_.get().must()))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"invalid declaration of an explicit object member function",
                    ),
                ));
            }
            f_ref.explicit_object().set(true);
        }
        f_ref
            .is_static
            .set(f_ref.member.get() && (s.is_static || explicit));
        Ok(())
    }

    pub(in super::super) fn new_function(
        &self,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        name: &DeclaredName<'a>,
        (scope, where_): (ArenaNode<'a, Scope>, ArenaNode<'a, Scope>),
        signature: &'a Type,
        templated: bool,
        location: u32,
    ) -> Result<ArenaNode<'a, FunctionEntity>, AnalyzerFailure> {
        if info.qualifier.is_some() {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(
                    c"qualified definition does not match a declaration",
                ),
            ));
        }
        let where_ref = where_.as_ref();
        let info_type = info.r#type.must();
        let f = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            name.key,
            Some(where_),
            Some(info_type),
        ));
        let f_ref = f.as_ref();
        f_ref.overloadable().set(info.overloadable);
        f.set_cstr_link(
            |f| &f.label,
            Some(
                name.label
                    .unwrap_or_else(|| BorrowedCStr::new(name.key.must().spelling_cstr())),
            ),
        );
        if let Some(asm_label) = info.asm_label {
            crate::compat::cpp_try!(self.graph_.set_asm_label(f.as_ptr().cast(), asm_label));
        }
        f_ref.templated.set(templated);
        f.set_link_ref(|f| &f.signature, Some(signature));
        f_ref
            .placeholder_result
            .set(self.holds_auto(info_type.element_type()));
        if f_ref.placeholder_result.get() && self.cxx20_.get() {
            crate::compat::cpp_try!(self.note_placeholder_constraint(
                f.as_ptr().cast(),
                Self::result_placeholder(s.type_specifier, || {
                    info.function_suffix.map(RefNode::get)
                },),
            ));
        }
        f_ref.member.set(where_ref.kind == ScopeKind::Class);
        if self.cxx_edition_.get() >= 23 {
            self.set_function_receiver(f_ref, s, info, name, location)?;
        } else {
            f_ref.is_static.set(f_ref.member.get() && s.is_static);
        }
        f_ref.is_constexpr.set(s.is_constexpr);
        f_ref.is_consteval().set(s.is_consteval);
        f_ref.is_virtual.set(s.is_virtual);
        let key_ptr = name.key.map_or(ptr::null(), ptr::from_ref);
        f_ref.constructor.set(
            key_ptr
                == self
                    .constructor_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref),
        );
        f_ref.destructor.set(
            key_ptr
                == self
                    .destructor_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref),
        );
        f_ref.conversion.set(
            key_ptr
                == self
                    .conversion_key_
                    .get()
                    .map_or(ptr::null(), ptr::from_ref),
        );
        f_ref
            .friend_defaults
            .set(s.is_friend && info.parameters.is_some_and(|p| p.has_defaults));
        if f_ref.member.get() && info_type.canonical_type().r#ref != RefQualifier::None {
            self.ref_qualified_members_
                .set(self.ref_qualified_members_.get().wrapping_add(1));
        }
        if f_ref.conversion.get() && where_ref.kind == ScopeKind::Class {
            where_ref
                .entity
                .get_as::<ClassEntity>()
                .must()
                .has_conversion_functions
                .set(true);
        }
        if s.is_virtual
            && let Some(owner_cls) = where_ref.entity.get_as::<ClassEntity>()
        {
            owner_cls.polymorphic.set(true);
        }
        if where_ref.kind == ScopeKind::Namespace {
            f_ref.internal_linkage.set(
                s.is_static
                    || (where_ref
                        .entity
                        .get_as::<NamespaceEntity>()
                        .must()
                        .internal
                        .get()
                        && !self.c_language_.get()),
            );
            f_ref.c_linkage.set(self.c_language_.get());
            if !templated {
                crate::compat::cpp_try!(self.agree_block_linkage(
                    f.as_graph_ref().upcast(),
                    f_ref.c_linkage.get(),
                    f_ref.internal_linkage.get(),
                    location,
                ));
            }
        } else if self.c_source_.get() && where_ref.kind == ScopeKind::Block {
            self.bind_c_block_function(f, s, info, name, scope, (where_, location))?;
        } else if where_ref.kind == ScopeKind::Block && !templated {
            let space = Self::enclosing_namespace(where_ref);
            let name_key = name.key.must();
            let entry = self.names_.find(space, name_key);
            if let Some(entry) = entry
                && (entry.value.is_some_and(|value| {
                    value
                        .entity
                        .get()
                        .is_some_and(|e| ptr::eq(e.owner.ptr(), space))
                        && value.kind != BindingKind::Function
                }) || entry.r#type.is_some_and(|ty| {
                    ty.entity
                        .get()
                        .is_some_and(|e| ptr::eq(e.owner.ptr(), space))
                        && (ty.kind != BindingKind::Type || IsClassTemplate(Some(ty.as_ref())))
                }))
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a block-scope function conflicts with another namespace entity",
                    ),
                ));
            }
            let same = self
                .names_
                .overload(space, name_key, signature, ptr::null());
            let outer = same.and_then(|same| {
                let entity = same
                    .get_same_link(|n| &n.binding)?
                    .get_same_link(|b| &b.entity)?;
                ptr::eq(entity.owner.ptr(), space).then(|| entity.cast::<FunctionEntity>())
            });
            if let Some(outer) = outer {
                let outer_ref = outer.as_ref();
                if outer_ref.friend_defaults.get() {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a friend supplying defaults is not the only declaration",
                        ),
                    ));
                }
                if crate::compat::cpp_try!(self.declared_type(outer_ref.base.r#type.get().must()))
                    .element
                    .ptr()
                    != crate::compat::cpp_try!(self.declared_type(info_type))
                        .element
                        .ptr()
                    || outer_ref.placeholder_result.get() != f_ref.placeholder_result.get()
                {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a block-scope declaration of a function with another type",
                        ),
                    ));
                }
                f_ref.internal_linkage.set(outer_ref.internal_linkage.get());
                f_ref.c_linkage.set(outer_ref.c_linkage.get());
                f.set_same_link(
                    |f| &f.denotes,
                    Some(outer.get_same_link(|o| &o.denotes).unwrap_or(outer)),
                );
            } else {
                f_ref.c_linkage.set(self.c_language_.get());
                crate::compat::cpp_try!(self.note_block_linkage(
                    f.as_graph_ref().upcast(),
                    where_ref,
                    self.c_language_.get(),
                ));
            }
        }
        if name.kind == NameComponentKind::LiteralOperator {
            f_ref
                .operator_token
                .set(super::super::token_kind_h::TokenKind::KW_OPERATOR);
            crate::compat::cpp_try!(self.literal_operator_declaration(f_ref, location));
        }
        if name.kind == NameComponentKind::Operator {
            f_ref.is_operator.set(true);
            let last = info.name.must().get().last_component();
            f_ref.operator_token.set(last.op);
            f_ref.operator_array.set(last.array_form);
            if f_ref.member.get()
                && (f_ref.operator_token.get() == super::super::token_kind_h::TokenKind::KW_NEW
                    || f_ref.operator_token.get()
                        == super::super::token_kind_h::TokenKind::KW_DELETE)
            {
                f_ref.is_static.set(true);
            } else if f_ref.is_static.get()
                && !(self.hosted_.get()
                    && f_ref.operator_token.get()
                        == super::super::token_kind_h::TokenKind::OP_LPAREN)
            {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"a static member operator function"),
                ));
            }
        }
        self.set_function_specifications(f, f_ref, (s, info), scope, where_ref, location)
    }

    fn set_function_specifications(
        &self,
        f: ArenaNode<'a, FunctionEntity>,
        f_ref: &'a FunctionEntity,
        (s, info): (&Specifiers<'a>, &DeclaratorInfo<'a>),
        scope: ArenaNode<'a, Scope>,
        where_ref: &'a Scope,
        location: u32,
    ) -> Result<ArenaNode<'a, FunctionEntity>, AnalyzerFailure> {
        let suffix_ref = info.function_suffix.map(RefNode::get);
        f_ref
            .nothrow
            .set(Self::NonThrowingSpecification(suffix_ref));
        f_ref
            .exception_spec
            .set(Self::HasExceptionSpecification(suffix_ref));
        f_ref.system_nothrow().set(
            f_ref.nothrow.get()
                && f_ref.c_linkage.get()
                && self
                    .positions_
                    .get()
                    .is_some_and(|p| p.in_system_header(location)),
        );
        let after = info.after.unwrap_or(scope);
        if let Some(suffix) = info.function_suffix {
            crate::compat::cpp_try!(self.pending_noexcept(f, suffix, info.parameters, after));
        }
        crate::compat::cpp_try!(self.record_throw_specification(f, info.function_suffix, after));
        if f_ref.is_operator.get()
            && f_ref.operator_token.get() == super::super::token_kind_h::TokenKind::KW_DELETE
            && !f_ref.exception_spec.get()
        {
            f_ref.nothrow.set(true);
        }
        f_ref.is_explicit.set(s.is_explicit);
        if let Some(cond) = s.explicit_condition
            && self.template_depth_.get() == 0
        {
            f_ref.is_explicit.set(crate::compat::cpp_try!(
                self.explicit_value(cond, scope, true)
            ));
        } else if let Some(cond) = s.explicit_condition {
            f_ref.is_explicit.set(false);
            crate::compat::cpp_try!(
                self.explicit_index_
                    .set(f.as_ptr().cast(), self.explicits_.len() as u32)
            );
            crate::compat::cpp_try!(self.explicits_.push(
                super::super::analyzer_h::PendingExplicit {
                    condition: cond,
                    scope,
                }
            ));
        }
        if self.cxx17_.get() && f_ref.constructor.get() && f_ref.is_explicit.get() {
            where_ref
                .entity
                .get_as::<ClassEntity>()
                .must()
                .not_aggregate
                .set(true);
        }
        Ok(f)
    }

    pub(in super::super) fn friend_specialization(
        &self,
        info: &DeclaratorInfo<'a>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        let where_node = self.declaration_scope_node(scope);
        let where_ = where_node.as_ref();
        let befriending = where_.entity.handle().must().cast::<ClassEntity>();
        let info_type = info.r#type.must();
        let function = if !Self::templated_class(Some(where_)) {
            if !info.name.must().get().last_component().has_arguments {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a qualified friend declaration names no declared function",
                    ),
                ));
            }
            let Some(function) =
                crate::compat::cpp_try!(self.declared_specialization(info, scope, location,))
            else {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a friend declaration names no function template specialization",
                    ),
                ));
            };
            crate::compat::cpp_try!(Self::befriend_function(self, function, befriending));
            function
        } else {
            let key = crate::compat::cpp_try!(self.specialization_key(info.name.must().get()));
            let owner = info
                .qualifier
                .unwrap_or_else(|| Self::enclosing_namespace_node(where_node));
            let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
                EntityKind::Function,
                key,
                Some(owner),
                Some(info_type),
            ));
            let label = function
                .as_ref()
                .base
                .name
                .borrow()
                .map(|n| BorrowedCStr::new(n.spelling_cstr()));
            function.set_cstr_link(|f| &f.label, label);
            let sig = crate::compat::cpp_try!(self.signature_of(info_type));
            function.set_link_ref(|f| &f.signature, Some(sig));
            function
        };
        let function_ref = function.as_ref();
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            function_ref.base.name.borrow(),
            Some(function.upcast()),
            Some(info_type),
        ));
        let binding_ref = binding.as_ref();
        crate::semantic_graph_h::Binding::set_hidden(binding_ref, true);
        crate::semantic_graph_h::Binding::set_invisible(binding_ref, true);
        function.copy_same_link(|f| &f.base.owner, binding, |b| &b.declared_in);
        Ok(Some(binding))
    }
}

pub(crate) struct FunctionDefinition {
    definition: bool,
    deleted: bool,
    exceptions: bool,
}

type BoundFunction<'a> = (ArenaNode<'a, Binding>, ArenaNode<'a, FunctionEntity>);
