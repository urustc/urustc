use super::*;

struct QualifiedClassDefinition<'a> {
    entity: ArenaNode<'a, ClassEntity>,
    enclosing: ArenaNode<'a, Scope>,
    parent: ArenaNode<'a, Scope>,
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn enum_specifier(
        &self,
        s: RefNode<'a, EnumSpecifier>,
        scope: ArenaNode<'a, Scope>,
        lone: bool,
        printed: Option<&mut Option<ArenaNode<'a, Binding>>>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let s_ref = s.get();
        crate::compat::cpp_try!(self.reject_noreturn(
            s_ref.attributes.get(),
            c"noreturn attribute on an enumeration",
        ));
        let mut attribute = s_ref.attributes.get();
        while let Some(current) = attribute {
            if current.kind == AttributeKind::Alignas && !current.gnu {
                return Err(self.error(
                    current.location,
                    Message::new(c"alignment-specifier on an enumeration"),
                ));
            }
            attribute = current.get().next.get();
        }
        let mut where_ = self.declaration_scope_node(scope);
        while self.c_source_.get() && where_.kind == ScopeKind::Class {
            where_ = where_.get_same_link(|sc| &sc.parent).must();
        }
        let name = s_ref.name.get();
        let mut underlying: Option<&'a Type> = None;
        let mut new_fixed_definition = false;
        if let Some(written_underlying) = s_ref.underlying.get() {
            let mut prior: Option<&'a EnumEntity> = None;
            if self.c23_.get() && s_ref.has_body && name.is_some_and(|name| !name.qualified()) {
                let entry = self.names_.find(
                    where_.as_ref(),
                    name.must().last_component().identifier().must(),
                );
                if let Some(tag) = entry.and_then(|entry| entry.tag)
                    && let Some(e) = tag.as_ref().entity.get_as::<EnumEntity>()
                {
                    prior = Some(e);
                }
                if prior.is_some_and(|prior| prior.definition_active.get()) {
                    return Err(self.error(
                        s_ref.location,
                        Message::new(c"nested enumeration redefinition"),
                    ));
                }
                new_fixed_definition = prior.is_none();
            }
            let _active = CEnumDefinition::new(prior);
            let u = crate::compat::cpp_try!(self.type_id(written_underlying.get(), scope))
                .must()
                .unqualified_type();
            underlying = Some(u);
            if !IsIntegralType(u) && !(self.template_depth_.get() != 0 && self.dependent_type(u)) {
                return Err(self.error(
                    s_ref.location,
                    Message::new(c"enumeration underlying type is not integral"),
                ));
            }
            if self.c_source_.get() {
                if u.kind == TypeKind::BitInt {
                    return Err(self.error(
                        s_ref.location,
                        Message::new(c"a bit-precise integer type cannot be an enumeration base"),
                    ));
                }
                if !self.c23_.get()
                    && let Some(positions) = self.positions_.get()
                {
                    let message = c"a fixed enumeration base is a C23 extension";
                    if !crate::compat::cpp_try!(
                        positions.allow_gnu_c_extension(s_ref.location, message)
                    ) {
                        return Err(self.error(s_ref.location, Message::new(message)));
                    }
                }
            }
        }
        if self.c_source_.get() && name.is_some_and(|name| name.qualified()) {
            return Err(self.error(
                name.must().location,
                Message::new(c"a C enumeration tag must be an unqualified identifier"),
            ));
        }
        if lone
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
            && name.is_none_or(|name| !name.qualified())
        {
            return Err(self.error(
                s_ref.location,
                Message::new(c"an enumeration cannot be declared as a template"),
            ));
        }
        if name.is_some_and(|name| name.last_component().has_arguments) {
            return Err(self.error(
                name.must().location,
                Message::new(c"template-ids are not supported here"),
            ));
        }
        if self.template_depth_.get() != 0
            && name.is_some_and(|name| !name.qualified())
            && (s_ref.has_body || lone)
        {
            let name = name.must();
            crate::compat::cpp_try!(self.check_template_parameter_name(
                Some(scope.as_ref()),
                name.last_component().identifier(),
                name.location,
            ));
        }
        if self.template_depth_.get() != 0 {
            for e in s_ref.enumerators.as_slice() {
                crate::compat::cpp_try!(self.check_template_parameter_name(
                    Some(scope.as_ref()),
                    e.name.get(),
                    e.location,
                ));
            }
        }
        if self.c_source_.get()
            && let Some(name) = name
            && !s_ref.has_body
            && underlying.is_none()
            && !s_ref.scoped
        {
            let tag = self
                .names_
                .c_tag(scope.as_ref(), name.last_component().identifier().must());
            let entity = tag.and_then(|tag| tag.get_same_link(|b| &b.entity));
            if let Some(ent) = entity
                && ent.as_ref().kind() != EntityKind::Enum
            {
                return Err(self.error(
                    name.location,
                    Message::new(c"elaborated enum specifier does not name an enumeration"),
                ));
            }
            let forward = entity.is_none_or(|ent| {
                ent.downcast::<EnumEntity>()
                    .must()
                    .as_ref()
                    .underlying
                    .is_null()
            });
            if forward || lone {
                let message = if forward {
                    c"a forward reference to an enumeration is a GNU C extension"
                } else {
                    c"an empty redeclaration of an enumeration is a GNU C extension"
                };
                if let Some(positions) = self.positions_.get()
                    && !crate::compat::cpp_try!(
                        positions.allow_gnu_c_extension(s_ref.location, message)
                    )
                {
                    return Err(self.error(s_ref.location, Message::new(message)));
                }
            }
            if let Some(ent) = entity {
                return Ok(Some(ent));
            }
        } else if let Some(name) = name
            && !s_ref.has_body
            && !lone
        {
            if s_ref.scoped || underlying.is_some() {
                return Err(self.error(
                    s_ref.location,
                    Message::new(c"invalid elaborated enumeration specifier"),
                ));
            }
            let result = crate::compat::cpp_try!(self.lookup_name(
                name.get(),
                scope,
                LookupFilter::Elaborated,
            ));
            if self.failed() {
                return Ok(None);
            }
            let binding_node = result.binding.must();
            let binding = binding_node.as_ref();
            if binding.kind != BindingKind::Type
                || binding.entity.get().must().kind() != EntityKind::Enum
            {
                return Err(self.error(
                    name.location,
                    Message::new(c"elaborated enum specifier does not name an enumeration"),
                ));
            }
            return Ok(binding_node.get_same_link(|b| &b.entity));
        }
        self.declare_enum_specifier(
            s,
            name,
            scope,
            where_,
            (underlying, new_fixed_definition),
            printed,
        )
    }

    fn declare_enum_specifier(
        &self,
        s: RefNode<'a, EnumSpecifier>,
        name: Option<RefNode<'a, Name>>,
        scope: ArenaNode<'a, Scope>,
        where_: ArenaNode<'a, Scope>,
        (underlying, new_fixed_definition): (Option<&'a Type>, bool),
        printed: Option<&mut Option<ArenaNode<'a, Binding>>>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let s_ref = s.get();
        if self.explicit_specialization_.get() && name.is_none_or(|name| !name.qualified()) {
            return Err(self.error(
                s_ref.location,
                Message::new(
                    c"enumeration specialization names no member of a class template instance",
                ),
            ));
        }
        let Some(name) = name else {
            if !s_ref.has_body || s_ref.scoped {
                return Err(self.error(
                    s_ref.location,
                    Message::new(
                        c"an enumeration without a name needs a body and cannot be scoped",
                    ),
                ));
            }
            let entity = crate::compat::cpp_try!(self.new_entity_node::<EnumEntity>(
                EntityKind::Enum,
                None,
                Some(where_),
                None,
            ));
            let ty = crate::compat::cpp_try!(self.types_.named(TypeKind::Enum, entity.upcast()));
            entity.set_link_ref(|e| &e.base.r#type, Some(ty));
            crate::compat::cpp_try!(self.number_unnamed_local_type(&entity.as_ref().base));
            entity.fixed.set(underlying.is_some());
            entity.set_link_ref(|e| &e.underlying, underlying);
            crate::compat::cpp_try!(self.class_linkage_attributes(
                entity.as_graph_ref().upcast(),
                s_ref.attributes.get(),
                false,
                false,
                s_ref.location,
            ));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                None,
                Some(entity.upcast()),
                Some(ty),
            ));
            Binding::set_hidden(binding.as_ref(), true);
            binding.key.set(TokenKind::KW_ENUM);
            Self::print_in_node(scope, binding);
            if let Some(slot) = printed {
                *slot = Some(binding);
            }
            crate::compat::cpp_try!(self.enumerators(
                entity,
                s,
                Some(binding.as_ref()),
                Some(scope),
                where_,
                where_,
            ));
            return Ok(Some(entity.upcast()));
        };
        if name.qualified() {
            if !s_ref.has_body && !self.explicit_specialization_.get() {
                return Err(self.error(
                    name.location,
                    Message::new(c"qualified opaque enumeration declaration"),
                ));
            }
            return self.qualified_enum_definition(s, underlying, scope, printed);
        }
        let identifier = name.get().last_component().identifier().must();
        if let Some(entity) =
            crate::compat::cpp_try!(self.redeclared_enum(s_ref, where_.as_ref(), underlying))
        {
            let redeclared = entity.as_ref();
            crate::compat::cpp_try!(self.class_linkage_attributes(
                entity.as_graph_ref().upcast(),
                s_ref.attributes.get(),
                false,
                true,
                s_ref.location,
            ));
            if s_ref.has_body {
                if new_fixed_definition && redeclared.defined.get() {
                    return Err(self.error(
                        s_ref.location,
                        Message::new(c"nested enumeration redefinition"),
                    ));
                }
                if redeclared.defined.get() && !self.c23_.get() {
                    return Err(
                        self.error(s_ref.location, Message::new(c"enumeration redefinition"))
                    );
                }
                let entry = self.names_.find(where_.as_ref(), identifier).must();
                let enum_scope = if redeclared.scoped.get() {
                    entity.get_same_link(|e| &e.scope)
                } else {
                    None
                };
                let enum_lookup = if redeclared.scoped.get() {
                    enum_scope.must()
                } else {
                    where_
                };
                crate::compat::cpp_try!(self.enumerators(
                    entity,
                    s,
                    entry.tag.map(ArenaNode::as_ref),
                    if redeclared.scoped.get() {
                        enum_scope
                    } else {
                        Some(scope)
                    },
                    enum_lookup,
                    enum_lookup,
                ));
            }
            return Ok(Some(entity.upcast()));
        }
        crate::compat::cpp_try!(self.check_type_name_conflict(
            where_.as_ref(),
            identifier,
            None,
            name.location,
        ));
        if !self.c_source_.get() && !s_ref.has_body && !s_ref.scoped && underlying.is_none() {
            return Err(self.error(
                s_ref.location,
                Message::new(c"an opaque unscoped enumeration needs an underlying type"),
            ));
        }
        let entity = crate::compat::cpp_try!(self.new_entity_node::<EnumEntity>(
            EntityKind::Enum,
            Some(identifier),
            Some(where_),
            None,
        ));
        let ty = crate::compat::cpp_try!(self.types_.named(TypeKind::Enum, entity.upcast()));
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        let entity_ref = entity.as_ref();
        entity_ref.scoped.set(s_ref.scoped);
        entity_ref.fixed.set(s_ref.scoped || underlying.is_some());
        entity.set_link_ref(
            |e| &e.underlying,
            if underlying.is_some() {
                underlying
            } else if s_ref.scoped {
                self.types_.fundamental_record(FundamentalType::Int)
            } else {
                None
            },
        );
        let label = BorrowedCStr::new(identifier.spelling_cstr());
        entity.set_cstr_link(|e| &e.label, Some(label));
        crate::compat::cpp_try!(self.class_linkage_attributes(
            entity.as_graph_ref().upcast(),
            s_ref.attributes.get(),
            false,
            false,
            s_ref.location,
        ));
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            Some(identifier),
            Some(entity.upcast()),
            Some(ty),
        ));
        binding.key.set(TokenKind::KW_ENUM);
        Binding::set_scoped(binding.as_ref(), s_ref.scoped);
        Self::print_in_node(scope, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        if let Some(slot) = printed {
            *slot = Some(binding);
        }
        let enum_scope = if s_ref.scoped {
            let created = crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::Enum,
                Some(scope),
                Some(scope),
                Some(entity.upcast()),
                Some(label),
            ));
            entity.set_same_link(|e| &e.scope, Some(created));
            Some(created)
        } else {
            None
        };
        if s_ref.has_body {
            let enum_lookup = if s_ref.scoped {
                enum_scope.must()
            } else {
                where_
            };
            crate::compat::cpp_try!(self.enumerators(
                entity,
                s,
                Some(binding.as_ref()),
                if s_ref.scoped {
                    enum_scope
                } else {
                    Some(scope)
                },
                enum_lookup,
                enum_lookup,
            ));
        } else if Self::instance_class(Some(where_.as_ref())) {
            crate::compat::cpp_try!(self.declare_member_enum_instance(
                entity,
                where_.as_ref().entity.get_as::<ClassEntity>().must(),
            ));
        }
        Ok(Some(entity.upcast()))
    }

    pub(in super::super) fn qualified_enum_definition(
        &self,
        s: RefNode<'a, EnumSpecifier>,
        underlying: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        printed: Option<&mut Option<ArenaNode<'a, Binding>>>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let s_ref = s.get();
        let name = s_ref.name.get().must();
        let prefix = crate::compat::cpp_try!(self.name_prefix_of(name.get(), scope, true));
        let Some(prefix_scope_handle) = prefix.scope else {
            return Err(self.error(
                name.location,
                Message::new(c"qualified enumeration name must name a class or namespace member"),
            ));
        };
        let prefix_scope = prefix_scope_handle.get();
        if prefix_scope.kind == ScopeKind::Enum {
            return Err(self.error(
                name.location,
                Message::new(c"qualified enumeration name must name a class or namespace member"),
            ));
        }
        let prefix_scope_node = self.arena_.own_graph(prefix_scope_handle);
        if self.explicit_specialization_.get() {
            if !Self::instance_class(Some(prefix_scope)) {
                return Err(self.error(
                    name.location,
                    Message::new(
                        c"enumeration specialization names no member of a class template instance",
                    ),
                ));
            }
            if self.specialization_levels_.get()
                != crate::compat::cpp_try!(Self::SpecializedEnclosing(Some(prefix_scope)))
            {
                return Err(self.error(
                    name.location,
                    Message::new(c"enumeration specialization with the wrong number of template<>"),
                ));
            }
            self.explicit_specialization_.set(false);
        }
        let where_ = self.declaration_scope_node(scope);
        if where_.kind != ScopeKind::Namespace {
            return Err(self.error(
                name.location,
                Message::new(c"a qualified enumeration definition outside a namespace"),
            ));
        }
        if !Self::encloses(Some(where_.as_ref()), Some(prefix_scope)) {
            return Err(self.error(
                name.location,
                Message::new(c"enumeration definition in a scope that does not enclose it"),
            ));
        }
        let Some(entity) =
            crate::compat::cpp_try!(self.redeclared_enum(s_ref, prefix_scope, underlying))
        else {
            return Err(self.error(
                name.location,
                Message::new(c"qualified enumeration does not match a declaration"),
            ));
        };
        crate::compat::cpp_try!(self.class_linkage_attributes(
            entity.as_graph_ref().upcast(),
            s_ref.attributes.get(),
            false,
            true,
            s_ref.location,
        ));
        if !s_ref.has_body {
            return Ok(Some(entity.upcast()));
        }
        let entity_ref = entity.as_ref();
        if entity_ref.defined.get() {
            return Err(self.error(s_ref.location, Message::new(c"enumeration redefinition")));
        }
        let mut waiting: Option<ArenaNode<'a, EnumEntity>> = None;
        let mut values: Option<ArenaNode<'a, Scope>> = None;
        if self.template_depth_.get() != 0 && Self::templated_class(Some(prefix_scope)) {
            if scope.kind == ScopeKind::TemplateParameters {
                let target_scope = if entity_ref.scoped.get() {
                    entity.get_same_link(|e| &e.scope).must()
                } else {
                    prefix_scope_node
                };
                values = Some(crate::compat::cpp_try!(
                    self.qualified_lookup_scope(target_scope, scope)
                ));
            }
            let facts = crate::compat::cpp_try!(self.enum_template_facts(entity));
            facts.set_link_ref_node(|f| &f.definition, Some(s));
            facts.set_same_link(
                |f| &f.parameters,
                (scope.kind == ScopeKind::TemplateParameters).then_some(scope),
            );
            facts.definition_ordinal.set(self.definition_point());
            waiting = facts
                .as_ref()
                .waiting
                .handle()
                .map(|h| self.arena_.own_graph(h));
            facts.waiting.clear();
        }
        let last_ident = name.get().last_component().identifier().must();
        if !entity_ref.scoped.get() {
            let first = self
                .names_
                .find(prefix_scope, last_ident)
                .and_then(|entry| entry.tag)
                .map(ArenaNode::as_ref);
            crate::compat::cpp_try!(self.enumerators(
                entity,
                s,
                first,
                Some(prefix_scope_node),
                prefix_scope_node,
                values.unwrap_or(prefix_scope_node),
            ));
        } else {
            let written = crate::compat::cpp_try!(super::super::ast_render_cpp::RenderName(name));
            let label = crate::compat::cpp_try!(self.copy_label_bytes(written.as_bytes()));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                Some(last_ident),
                Some(entity.upcast()),
                entity_ref.base.r#type.get(),
            ));
            binding.set_cstr_link(|b| &b.label, Some(label));
            binding.key.set(TokenKind::KW_ENUM);
            Binding::set_scoped(binding.as_ref(), true);
            Self::print_in_node(scope, binding);
            if let Some(slot) = printed {
                *slot = Some(binding);
            }
            let enum_scope = entity.get_same_link(|e| &e.scope).must();
            let print = crate::compat::cpp_try!(self.new_scope_node(
                ScopeKind::Enum,
                Some(enum_scope),
                Some(scope),
                Some(entity.upcast()),
                Some(label),
            ));
            crate::compat::cpp_try!(self.enumerators(
                entity,
                s,
                Some(binding.as_ref()),
                Some(print),
                enum_scope,
                values.unwrap_or(enum_scope),
            ));
        }
        let mut instance = waiting;
        while let Some(inst) = instance {
            crate::compat::cpp_try!(self.instantiate_member_enum(inst));
            instance = inst
                .as_ref()
                .templ
                .get()
                .and_then(|t| t.next.handle())
                .map(|h| self.arena_.own_graph(h));
        }
        Ok(Some(entity.upcast()))
    }
    #[inline(never)]
    pub(in super::super) fn enumerators(
        &self,
        entity: ArenaNode<'a, EnumEntity>,
        s: RefNode<'a, EnumSpecifier>,
        declaration: Option<&'a Binding>,
        print: Option<ArenaNode<'a, Scope>>,
        lookup: ArenaNode<'a, Scope>,
        values: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        if self.c23_.get() {
            return self.c23_enumerators(entity, s, declaration, print, lookup);
        }
        let entity_ref = entity.as_ref();
        entity_ref.defined.set(true);
        let base = self.enumerator_scratch_.len();
        let mut previous = Constant::zero();
        let mut fixed_kind = IntegralKind::new(32, true, false, false);
        let dependent = entity_ref.fixed.get()
            && !IntegralKindOf(entity_ref.underlying.get().must(), &mut fixed_kind);
        let fixed = entity_ref.fixed.get() && !dependent;
        let c_enum = self.c_source_.get() && !fixed;
        let s_ref = s.get();
        let packed = !entity_ref.fixed.get() && packed_enum(s_ref);
        let int_type = self.types_.fundamental_record(FundamentalType::Int).must();
        let mut wide_c_enum = false;
        let mut value_dependent = false;
        // C++ range-for fixes its end before the first demand.
        let members = s_ref.enumerators.as_slice();
        for enumerator in members {
            if let Some(expr) = enumerator.value.get()
                && self.template_depth_.get() != 0
            {
                crate::compat::cpp_try!(self.expression_walk(Some(expr), values, false));
                value_dependent = crate::compat::cpp_try!(self.instantiation_dependent(
                    Some(expr),
                    values.as_ref(),
                    false,
                ));
            }
            let mut value = Constant {
                bits: 0,
                r#type: if fixed {
                    entity_ref.underlying.get()
                } else {
                    Some(int_type)
                },
            };
            if let Some(expr) = enumerator.value.get()
                && self.template_depth_.get() == 0
            {
                if self.semantic() {
                    crate::compat::cpp_try!(self.integral_constant_operand(
                        expr,
                        values,
                        if fixed {
                            entity_ref.underlying.get()
                        } else {
                            None
                        },
                    ));
                }
                if self.deferred_reserved_call() {
                    return Ok(());
                }
                crate::compat::cpp_try!(self.integer_constant_expression(
                    expr,
                    Some(values),
                    &mut value,
                    true,
                    None,
                    false,
                ));
                if IsScopedEnumeration(value.r#type.must()) {
                    return Err(self.error(
                        expr.location,
                        Message::new(
                            c"a scoped enumeration value does not convert implicitly to an integer",
                        ),
                    ));
                }
                if entity_ref.fixed.get() {
                    if !Representable(&value, fixed_kind) {
                        return Err(self.error(
                            expr.location,
                            Message::new(
                                c"enumerator value is not representable in the underlying type",
                            ),
                        ));
                    } else if !HeldAsWideConstant(&value, fixed_kind) {
                        return Err(self.error(
                            expr.location,
                            Message::new(
                                c"a 128-bit enumerator value beyond the 64-bit constants evaluated",
                            ),
                        ));
                    }
                    value = Constant {
                        bits: ConvertIntegral(value.bits, fixed_kind),
                        r#type: entity_ref.underlying.get(),
                    };
                } else if !c_enum {
                    value.r#type = Some(PromotedTypeRef(self.types_, value.r#type.must()));
                }
            } else if previous.r#type.is_some() && dependent {
                value = Constant {
                    bits: previous.bits.wrapping_add(1),
                    r#type: previous.r#type,
                };
            } else if previous.r#type.is_some() {
                value = crate::compat::cpp_try!(self.next_enumerator_value(
                    entity_ref,
                    &previous,
                    fixed_kind,
                    enumerator.location,
                ));
            }
            if c_enum {
                if value.bits <= i32::MAX as u64
                    || Representable(&value, IntegralKind::new(32, true, false, false))
                {
                    value.r#type = Some(int_type);
                } else {
                    let message =
                        c"an enumeration constant outside the range of int is a GNU C extension";
                    if let Some(positions) = self.positions_.get()
                        && !crate::compat::cpp_try!(
                            positions.allow_gnu_c_extension(enumerator.location, message)
                        )
                    {
                        return Err(self.error(enumerator.location, Message::new(message)));
                    }
                    value.r#type = Some(PromotedTypeRef(self.types_, value.r#type.must()));
                    wide_c_enum = true;
                }
                if !entity_ref.negative.get() && (value.bits as i64) < 0 {
                    entity_ref.negative.set(
                        value.r#type.is_some_and(|t| ptr::eq(t, int_type))
                            || IsSignedConstant(&value),
                    );
                }
            }
            if !c_enum && packed && (value.bits as i64) < 0 && IsSignedConstant(&value) {
                entity_ref.negative.set(true);
            }
            previous = value;
            let constant = crate::compat::cpp_try!(self.new_entity_node::<EnumeratorEntity>(
                EntityKind::Enumerator,
                enumerator.name.get(),
                Some(lookup),
                entity_ref.base.r#type.get(),
            ));
            constant.set_link(|c| &c.enumeration, Some(entity));
            constant.value.set_bits(value.bits);
            constant.set_identity_link(|c| &c.value.r#type, value.r#type);
            constant.value_dependent.set(value_dependent);
            crate::compat::cpp_try!(self.bind_enumerator(
                constant,
                enumerator,
                declaration,
                print,
                lookup,
            ));
        }
        if c_enum && !wide_c_enum {
            let chosen = if packed {
                self.enumeration_underlying(base, entity_ref.negative.get(), true)
            } else if entity_ref.negative.get() {
                int_type
            } else {
                self.types_
                    .fundamental_record(FundamentalType::UnsignedInt)
                    .must()
            };
            entity.set_link_ref(|e| &e.underlying, Some(chosen));
        } else {
            if !entity_ref.fixed.get() {
                let chosen = self.enumeration_underlying(base, entity_ref.negative.get(), packed);
                entity.set_link_ref(|e| &e.underlying, Some(chosen));
            }
            let constant_type = if c_enum {
                entity_ref.underlying.get()
            } else {
                entity_ref.base.r#type.get()
            };
            let mut kind = fixed_kind;
            if !dependent {
                IntegralKindOf(entity_ref.underlying.get().must(), &mut kind);
            }
            let mut i = base;
            while i < self.enumerator_scratch_.len() {
                let constant = self.enumerator_scratch_.at(i);
                if !c_enum
                    && IsSignedConstant(&constant.value.get())
                    && (constant.value.get().bits as i64) < 0
                {
                    entity_ref.negative.set(true);
                }
                constant
                    .value
                    .set_bits(ConvertIntegral(constant.value.get().bits, kind));
                constant.set_identity_link(|c| &c.value.r#type, constant_type);
                i = i.wrapping_add(1);
            }
        }
        self.enumerator_scratch_.truncate(base);
        entity.set_link_ref_node(|e| &e.definition, Some(s));
        Ok(())
    }
    pub(super) fn bind_enumerator(
        &self,
        constant: ArenaNode<'a, EnumeratorEntity>,
        enumerator: &'a Enumerator,
        declaration: Option<&'a Binding>,
        print: Option<ArenaNode<'a, Scope>>,
        lookup: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let name = enumerator.name.get().must();
        let entry = self.names_.find(lookup.as_ref(), name);
        if entry.is_some_and(|entry| {
            entry.value.is_some()
                || entry.r#type.is_some_and(|ty| {
                    ty.kind != BindingKind::Type || IsClassTemplate(Some(ty.as_ref()))
                })
        }) {
            return Err(self.error(
                enumerator.location,
                Message::new(c"enumerator conflicts with an earlier declaration"),
            ));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Enumerator,
            Some(name),
            Some(constant.upcast()),
            constant.as_ref().base.r#type.get(),
        ));
        binding.set_link_ref(|b| &b.declaration, declaration);
        Binding::set_value_dependent(binding.as_ref(), constant.value_dependent.get());
        if let Some(print) = print {
            Self::print_in_node(print, binding);
        }
        crate::compat::cpp_try!(Self::declare_in(self, lookup, binding));
        if lookup.kind == ScopeKind::Class {
            binding.access.set(declaration.must().access.get());
        }
        crate::compat::cpp_try!(self.enumerator_scratch_.push(constant));
        Ok(())
    }
    pub(super) fn c23_enumerators(
        &self,
        entity: ArenaNode<'a, EnumEntity>,
        specifier: RefNode<'a, EnumSpecifier>,
        declaration: Option<&'a Binding>,
        print: Option<ArenaNode<'a, Scope>>,
        lookup: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let redeclaration = entity_ref.defined.get();
        let specifier_ref = specifier.get();
        if entity_ref.definition_active.get() || (redeclaration && entity_ref.definition.is_null())
        {
            return Err(self.error(
                specifier_ref.location,
                Message::new(c"nested enumeration redefinition"),
            ));
        }
        if redeclaration
            && entity_ref.definition.get().must().enumerators.len()
                != specifier_ref.enumerators.len()
        {
            return Err(self.error(
                specifier_ref.location,
                Message::new(c"enumeration redeclared with a different list of members"),
            ));
        }
        let _active = CEnumDefinition::new(Some(entity_ref));
        entity_ref.defined.set(true);
        let mut seen = FlatMap::<*const Identifier, bool, CEnumNameHash>::new();
        let base = self.enumerator_scratch_.len();
        let int_type = self.types_.fundamental_record(FundamentalType::Int).must();
        let mut int_kind = IntegralKind::new(0, false, false, false);
        let mut fixed_kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(int_type, &mut int_kind);
        if entity_ref.fixed.get() {
            IntegralKindOf(entity_ref.underlying.get().must(), &mut fixed_kind);
        }
        let mut range = CEnumRange::default();
        let mut previous_type: Option<&'a Type> = None;
        let mut previous = 0u128;
        let mut previous_negative = false;
        for enumerator in specifier_ref.enumerators.as_slice() {
            let mut ty = if entity_ref.fixed.get() {
                entity_ref.base.r#type.get().must()
            } else {
                int_type
            };
            let mut bits = 0u128;
            let mut negative = false;
            if let Some(expr) = enumerator.value.get() {
                if self.semantic() {
                    crate::compat::cpp_try!(self.integral_constant_operand(expr, lookup, None));
                }
                if self.deferred_reserved_call() {
                    return Ok(());
                }
                let mut value = Constant::zero();
                let mut high = 0;
                if !crate::compat::cpp_try!(self.integer_constant_expression(
                    expr,
                    Some(lookup),
                    &mut value,
                    true,
                    Some(&mut high),
                    false,
                )) {
                    return Ok(());
                }
                bits = (u128::from(high) << 64) | u128::from(value.bits);
                negative = high >> 63 != 0 && IsSignedConstant(&value);
                if !entity_ref.fixed.get()
                    && let Some(value_type) = value.r#type
                    && !ptr::eq(value_type, int_type)
                    && !CEnumFits(bits, negative, int_kind)
                {
                    ty = value_type;
                }
            } else if let Some(prev_ty) = previous_type {
                bits = previous.wrapping_add(1);
                if bits == 0 && !previous_negative {
                    return Err(self.error(
                        enumerator.location,
                        Message::new(c"enumerator value overflows"),
                    ));
                }
                negative = previous_negative && bits != 0;
                if !entity_ref.fixed.get() {
                    let promoted = PromotedTypeRef(self.types_, prev_ty);
                    ty = CommonTypeRef(self.types_, promoted, int_type);
                    let mut kind = IntegralKind::new(0, false, false, false);
                    IntegralKindOf(ty, &mut kind);
                    if !CEnumFits(bits, negative, kind) {
                        let mut prior = IntegralKind::new(0, false, false, false);
                        IntegralKindOf(prev_ty, &mut prior);
                        let mut next = CEnumRange::default();
                        next.add(bits, negative);
                        let Some(next_ty) = next.r#type(self.types_, prior.is_signed, false) else {
                            return Err(self.error(
                                enumerator.location,
                                Message::new(
                                    c"enumerator value overflows the largest integer type",
                                ),
                            ));
                        };
                        ty = next_ty;
                    }
                }
            }
            if entity_ref.fixed.get() && !CEnumFits(bits, negative, fixed_kind) {
                return Err(self.error(
                    enumerator.location,
                    Message::new(c"enumerator value is not representable in the underlying type"),
                ));
            }
            previous = bits;
            previous_negative = negative;
            if redeclaration {
                let name = enumerator.name.get().must();
                let name_ptr = ptr::from_ref(name);
                let entry = self.names_.find(lookup.as_ref(), name);
                let different = c"enumeration redeclared with a different member";
                let Some(value) = entry
                    .and_then(|entry| entry.value)
                    .filter(|value| value.kind == BindingKind::Enumerator)
                else {
                    return Err(self.error(enumerator.location, Message::new(different)));
                };
                let original = value
                    .as_ref()
                    .entity
                    .handle()
                    .must()
                    .cast::<EnumeratorEntity>();
                if original.enumeration.ptr() != entity.as_ptr() {
                    return Err(self.error(enumerator.location, Message::new(different)));
                }
                if !seen.find(&name_ptr).is_null() {
                    return Err(self.error(
                        enumerator.location,
                        Message::new(c"duplicate member in enumeration redefinition"),
                    ));
                }
                if !SameCEnumValue(original, bits as u64, (bits >> 64) as u64, negative) {
                    return Err(self.error(
                        enumerator.location,
                        Message::new(c"enumerator redeclared with a different value"),
                    ));
                }
                previous_type = original.get().value.type_ref();
                crate::compat::cpp_try!(seen.insert(&name_ptr, &true));
                continue;
            }
            range.add(bits, negative);
            previous_type = Some(ty);
            let low = bits as u64;
            let high = (bits >> 64) as u64;
            let constant = if !ptr::eq(ty, int_type)
                && IsWideIntegral(ty)
                && WideHigh(Some(ty), low) != high
            {
                let node = crate::compat::cpp_try!(
                    super::super::entity_records_h::alloc_wide_enumerator_in(self.arena_, high)
                );
                node.set_identity_link(|e| &e.base.name, enumerator.name.get());
                node.set_same_link(|e| &e.base.owner, Some(lookup));
                node.set_link_ref(|e| &e.base.r#type, entity_ref.base.r#type.get());
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.graph_
                        .entities
                        .set(self.graph_.entities.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.graph_
                        .entities
                        .update(|mut counter| *counter.pre_increment());
                }
                node
            } else {
                crate::compat::cpp_try!(self.new_entity_node::<EnumeratorEntity>(
                    EntityKind::Enumerator,
                    enumerator.name.get(),
                    Some(lookup),
                    entity_ref.base.r#type.get(),
                ))
            };
            constant.set_link(|c| &c.enumeration, Some(entity));
            constant.value.set_bits(low);
            constant.set_identity_link(|c| &c.value.r#type, Some(ty));
            crate::compat::cpp_try!(self.bind_enumerator(
                constant,
                enumerator,
                declaration,
                print,
                lookup,
            ));
        }
        if redeclaration {
            return Ok(());
        }
        entity_ref.negative.set(range.least != 0);
        if !entity_ref.fixed.get() {
            let packed = packed_enum(specifier_ref);
            if range.fits(int_kind) {
                let chosen = if packed {
                    range.r#type(self.types_, entity_ref.negative.get(), true)
                } else if entity_ref.negative.get() {
                    Some(int_type)
                } else {
                    self.types_.fundamental_record(FundamentalType::UnsignedInt)
                };
                entity.set_link_ref(|e| &e.underlying, chosen);
            } else {
                let chosen = range.r#type(self.types_, entity_ref.negative.get(), packed);
                entity.set_link_ref(|e| &e.underlying, chosen);
                if entity_ref.underlying.is_null() {
                    return Err(self.error(
                        specifier_ref.location,
                        Message::new(c"no integer type can represent all enumeration values"),
                    ));
                }
                let enum_ty = entity_ref.base.r#type.get();
                let mut i = base;
                while i < self.enumerator_scratch_.len() {
                    let constant = self.enumerator_scratch_.at(i);
                    constant.set_identity_link(|c| &c.value.r#type, enum_ty);
                    i = i.wrapping_add(1);
                }
            }
        }
        self.enumerator_scratch_.truncate(base);
        entity.set_link_ref_node(|e| &e.definition, Some(specifier));
        Ok(())
    }
    pub(in super::super) fn next_enumerator_value(
        &self,
        entity: &'a EnumEntity,
        previous: &Constant<'a>,
        fixed_kind: IntegralKind,
        location: u32,
    ) -> Result<Constant<'a>, AnalyzerFailure> {
        let is_signed = IsSignedConstant(previous);
        let signed_previous = previous.bits as i64;
        if (is_signed && signed_previous == i64::MAX) || (!is_signed && previous.bits == u64::MAX) {
            if entity.fixed.get() || !is_signed {
                return Err(self.error(location, Message::new(c"enumerator value overflows")));
            }
            return Ok(Constant {
                bits: (i64::MAX as u64).wrapping_add(1),
                r#type: self
                    .types_
                    .fundamental_record(FundamentalType::UnsignedLongInt),
            });
        }
        let next = previous.bits.wrapping_add(1);
        let negative = is_signed && (next as i64) < 0;
        let wide = Constant {
            bits: next,
            r#type: self.types_.fundamental_record(if is_signed {
                FundamentalType::LongLongInt
            } else {
                FundamentalType::UnsignedLongLongInt
            }),
        };
        if entity.fixed.get() {
            if !Representable(&wide, fixed_kind) {
                return Err(self.error(
                    location,
                    Message::new(c"enumerator value is not representable in the underlying type"),
                ));
            }
            return Ok(Constant {
                bits: ConvertIntegral(next, fixed_kind),
                r#type: entity.underlying.get(),
            });
        }
        let mut previous_kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(previous.r#type.must(), &mut previous_kind);
        if Representable(&wide, previous_kind) {
            return Ok(Constant {
                bits: next,
                r#type: previous.r#type,
            });
        }
        Ok(Constant {
            bits: next,
            r#type: Some(SmallestTypeForRef(self.types_, next, negative)),
        })
    }
    pub(in super::super) fn enumeration_underlying(
        &self,
        base: usize,
        negative: bool,
        packed: bool,
    ) -> &'a Type {
        use FundamentalType as F;
        const CANDIDATES: [F; 10] = [
            F::SignedChar,
            F::UnsignedChar,
            F::ShortInt,
            F::UnsignedShortInt,
            F::Int,
            F::UnsignedInt,
            F::LongInt,
            F::UnsignedLongInt,
            F::LongLongInt,
            F::UnsignedLongLongInt,
        ];
        let first = if packed { 0 } else { 4 };
        for &candidate in &CANDIDATES[first..] {
            let ty = self.types_.fundamental_record(candidate).must();
            let mut kind = IntegralKind::new(0, false, false, false);
            IntegralKindOf(ty, &mut kind);
            if (self.c_source_.get() || packed) && kind.is_signed != negative {
                continue;
            }
            let mut fits = true;
            let mut i = base;
            while fits && i < self.enumerator_scratch_.len() {
                fits = Representable(&self.enumerator_scratch_.at(i).value.get(), kind);
                i = i.wrapping_add(1);
            }
            if fits {
                return ty;
            }
        }
        self.types_
            .fundamental_record(F::UnsignedLongLongInt)
            .must()
    }
    pub(in super::super) fn anonymous_class_label(
        &self,
        s: &ClassSpecifier,
        after: bool,
    ) -> Result<BorrowedCStr<'a>, AnalyzerFailure> {
        let mut buffer = [0u8; 80];
        let mut output = &mut buffer[..];
        write!(
            output,
            "__anonymous_union_type__{}_{}",
            s.first_token,
            s.end_token.wrapping_add(u64::from(after))
        )
        .unwrap();
        let length = 80 - output.len();
        Ok(crate::compat::cpp_try!(
            self.copy_label_bytes(&buffer[..length])
        ))
    }
    #[inline(never)]
    pub(in super::super) fn class_specifier(
        &self,
        s: RefNode<'a, ClassSpecifier>,
        scope: ArenaNode<'a, Scope>,
        out: &mut Specifiers<'a>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let s_ref = s.get();
        if s_ref.name.get().is_some_and(|n| !n.qualified())
            && self
                .template_scope_
                .get()
                .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
            && scope.parent.get().must().kind == ScopeKind::TemplateParameters
        {
            return Err(self.error(
                s_ref.location,
                Message::new(
                    c"an unqualified class declaration has extra template parameter lists",
                ),
            ));
        }
        let name = s_ref.name.get();
        let mut where_ = self.declaration_scope_node(scope);
        while self.c_source_.get() && where_.kind == ScopeKind::Class {
            where_ = where_.get_same_link(|sc| &sc.parent).must();
        }
        let mut print = scope;
        let mut parent = scope;
        let Some(name) = name else {
            let entity = crate::compat::cpp_try!(self.new_class(s_ref.key, None, Some(where_),));
            entity.anonymous.set(true);
            crate::compat::cpp_try!(self.number_unnamed_local_type(&entity.as_ref().base));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                None,
                Some(entity.upcast()),
                entity.as_ref().base.r#type.get(),
            ));
            Binding::set_hidden(binding.as_ref(), true);
            binding.key.set(s_ref.key);
            Self::print_in_node(print, binding);
            out.declared_binding = Some(binding);
            crate::compat::cpp_try!(self.class_linkage_attributes(
                entity.as_graph_ref().upcast(),
                s_ref.attributes.get(),
                false,
                false,
                s_ref.location,
            ));
            crate::compat::cpp_try!(self.class_body(entity, s, Some(parent), Some(print)));
            return Ok(Some(entity.upcast()));
        };
        let last = name.get().last_component();
        let under_head = self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()));
        if last.has_arguments && self.explicit_specialization_.get() && !under_head {
            return self.class_explicit_specialization(s, scope, out);
        }
        if last.has_arguments && under_head {
            return self.class_partial_specialization(s, scope, out);
        }
        if last.has_arguments {
            return Err(self.error(
                name.location,
                Message::new(
                    c"a class template-id named outside a class template specialization's declaration",
                ),
            ));
        }
        if last.kind != NameComponentKind::Identifier {
            return Err(self.error(name.location, Message::new(c"invalid class name")));
        }
        if !name.qualified()
            && Self::instance_class(Some(where_.as_ref()))
            && crate::compat::cpp_try!(self.declare_member_instance(
                Some(s),
                name,
                s_ref.key,
                where_,
                out,
            ))
        {
            return Ok(out.declared);
        }
        let last_ident = last.identifier().must();
        let mut parameters: Option<ArenaNode<'a, Scope>> = None;
        let mut existed = false;
        let entity: ArenaNode<'a, ClassEntity>;
        if name.qualified() {
            let definition = crate::compat::cpp_try!(self.qualified_class_definition(
                name,
                last_ident,
                scope,
                where_,
                &mut parameters
            ));
            entity = definition.entity;
            where_ = definition.enclosing;
            print = where_;
            parent = definition.parent;
        } else {
            crate::compat::cpp_try!(self.check_template_parameter_name(
                Some(scope.as_ref()),
                Some(last_ident),
                name.location,
            ));
            let entry = self.names_.find(where_.as_ref(), last_ident);
            if let Some(tag) = entry.and_then(|entry| entry.tag) {
                if tag.entity.get().must().kind() != EntityKind::Class {
                    return Err(self.error(
                        name.location,
                        Message::new(c"class name redeclared as a different kind of type"),
                    ));
                }
                entity = tag
                    .get_same_link(|b| &b.entity)
                    .must()
                    .cast::<ClassEntity>();
                existed = true;
            } else {
                crate::compat::cpp_try!(self.check_type_name_conflict(
                    where_.as_ref(),
                    last_ident,
                    None,
                    name.location,
                ));
                entity = crate::compat::cpp_try!(self.new_class(
                    s_ref.key,
                    Some(last_ident),
                    Some(where_),
                ));
            }
        }
        let class = entity.as_ref();
        if !class.scope.is_null() {
            return self.redefine_record(s, name, entity, where_, parent);
        }
        if IsUnion(s_ref.key) != IsUnion(class.key.get()) {
            return Err(self.error(
                name.location,
                Message::new(c"class-key does not agree with an earlier declaration"),
            ));
        }
        let pattern_member = class
            .templ
            .get()
            .is_some_and(|facts| facts.role.get() == TemplateRole::Pattern);
        if self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(scope.as_ref(), ts.as_ref()))
            && !pattern_member
        {
            let entry = self.names_.find(where_.as_ref(), last_ident);
            if entry.is_some_and(|entry| entry.value.is_some()) {
                return Err(self.error(
                    name.location,
                    Message::new(
                        c"a class template shares its name with a declaration in its scope",
                    ),
                ));
            }
            crate::compat::cpp_try!(self.declare_class_template(
                entity,
                existed || name.qualified(),
                name.location,
            ));
            parameters = Some(scope);
            if name.qualified() {
                parent = crate::compat::cpp_try!(self.qualified_lookup_scope(where_, scope));
            }
        } else if class
            .templ
            .get()
            .is_some_and(|facts| facts.role.get() == TemplateRole::Template)
        {
            return Err(self.error(
                name.location,
                Message::new(c"a class template redeclared as a class that is not a template"),
            ));
        } else if !name.qualified()
            && self.template_depth_.get() != 0
            && Self::templated_class(Some(where_.as_ref()))
        {
            crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Pattern));
        }
        if class.templ.get().is_some_and(|facts| {
            facts.role.get() == TemplateRole::Template || facts.role.get() == TemplateRole::Pattern
        }) {
            crate::compat::cpp_try!(self.define_pattern(entity, s, parameters));
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            Some(last_ident),
            Some(entity.upcast()),
            class.base.r#type.get(),
        ));
        binding.key.set(s_ref.key);
        Self::print_in_node(print, binding);
        crate::compat::cpp_try!(Self::declare_in(self, where_, binding));
        out.declared_binding = Some(binding);
        crate::compat::cpp_try!(self.class_linkage_attributes(
            entity.as_graph_ref().upcast(),
            s_ref.attributes.get(),
            false,
            existed || name.qualified(),
            name.location,
        ));
        let visibility = s_ref.pragma_visibility;
        if !self.c_source_.get() && visibility.specified && where_.kind == ScopeKind::Namespace {
            crate::compat::cpp_try!(
                self.graph_
                    .default_symbol_visibility(ptr::from_ref(&class.base), visibility.value)
            );
        }
        if under_head && !name.qualified() && Self::WithinInstance(Some(where_.as_ref())) {
            class.templ.get().must().definition.clear();
        } else {
            crate::compat::cpp_try!(self.class_body(entity, s, Some(parent), Some(print)));
        }
        if let Some(facts) = class.templ.get()
            && facts.definition.ptr() == s.as_ptr()
        {
            let stored = self.definition_point();
            class.templ.get().must().definition_ordinal().set(stored);
        }
        Ok(Some(entity.upcast()))
    }

    fn redefine_record(
        &self,
        s: RefNode<'a, ClassSpecifier>,
        name: RefNode<'a, Name>,
        entity: ArenaNode<'a, ClassEntity>,
        where_: ArenaNode<'a, Scope>,
        parent: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, Entity>>, AnalyzerFailure> {
        let s_ref = s.get();
        let class = entity.as_ref();
        if !self.c23_.get() || name.qualified() {
            return Err(self.error(name.location, Message::new(c"class redefinition")));
        }
        if !class.complete.get() || class.c_definition_active.get() {
            return Err(self.error(name.location, Message::new(c"nested record redefinition")));
        }
        if s_ref.key != class.key.get() {
            return Err(self.error(
                name.location,
                Message::new(c"class-key does not agree with an earlier declaration"),
            ));
        }
        let _active = CRecordRedefinition::new(class);
        let repeated = self.new_entity_node::<ClassEntity>(
            EntityKind::Class,
            class.base.name.borrow(),
            Some(where_),
            class.base.r#type.get(),
        )?;
        let repeated_ref = repeated.as_ref();
        repeated_ref.key.set(s_ref.key);
        repeated.set_cstr_link(|c| &c.label, class.label.as_cstr().map(BorrowedCStr::new));
        self.class_body(repeated, s, Some(parent), None)?;
        if !SameCRecordDefinition(class, repeated_ref, &self.aligned_variables_)? {
            return Err(self.error(
                name.location,
                Message::new(c"incompatible record redefinition"),
            ));
        }
        class
            .may_alias
            .set(class.may_alias.get() | repeated_ref.may_alias.get());
        self.class_linkage_attributes(
            entity.as_graph_ref().upcast(),
            s_ref.attributes.get(),
            false,
            true,
            s_ref.location,
        )?;
        Ok(Some(entity.upcast()))
    }

    fn qualified_class_definition(
        &self,
        name: RefNode<'a, Name>,
        last_ident: &'a Identifier,
        scope: ArenaNode<'a, Scope>,
        where_: ArenaNode<'a, Scope>,
        parameters: &mut Option<ArenaNode<'a, Scope>>,
    ) -> Result<QualifiedClassDefinition<'a>, AnalyzerFailure> {
        let saved_deferral = self.access_deferral_.get();
        let pending = self.pending_access_.len();
        if self.explicit_specialization_.get() {
            self.access_deferral_.set(if self.semantic() {
                Some(scope.as_ref())
            } else {
                None
            });
        }
        let prefix = crate::compat::cpp_try!(self.name_prefix_of(name.get(), scope, true));
        if self.explicit_specialization_.get() {
            self.pending_access_.truncate(pending);
        }
        self.access_deferral_.set(saved_deferral);
        let Some(prefix_scope_handle) = prefix.scope else {
            return Err(self.error(
                name.location,
                Message::new(c"qualified class name must name a class or namespace member"),
            ));
        };
        let prefix_scope = prefix_scope_handle.get();
        if prefix_scope.kind == ScopeKind::Enum {
            return Err(self.error(
                name.location,
                Message::new(c"qualified class name must name a class or namespace member"),
            ));
        }
        if !Self::encloses(Some(where_.as_ref()), Some(prefix_scope)) {
            return Err(self.error(
                name.location,
                Message::new(c"class definition in a scope that does not enclose it"),
            ));
        }
        let previous = crate::compat::cpp_try!(self.names_.qualified(
            prefix_scope,
            last_ident,
            LookupFilter::Elaborated,
        ));
        let class = previous
            .binding
            .and_then(|binding| binding.get_same_link(|b| &b.entity))
            .and_then(|entity| entity.downcast::<ClassEntity>());
        let Some(class) = class else {
            return Err(self.error(
                name.location,
                Message::new(c"qualified class definition does not match a declaration"),
            ));
        };
        let prefix_scope_node = self.arena_.own_graph(prefix_scope_handle);
        let mut parent = prefix_scope_node;
        if self.explicit_specialization_.get() {
            crate::compat::cpp_try!(self.explicit_member_class(
                class,
                prefix_scope,
                scope.as_ref(),
                name.location,
            ));
        }
        if scope.kind == ScopeKind::TemplateParameters
            && class
                .templ
                .get()
                .is_some_and(|facts| facts.role.get() == TemplateRole::Pattern)
        {
            parent = crate::compat::cpp_try!(self.qualified_lookup_scope(prefix_scope_node, scope));
            *parameters = Some(scope);
        } else if scope.kind != ScopeKind::TemplateParameters {
            parent = crate::compat::cpp_try!(self.qualified_lookup_scope(prefix_scope_node, scope));
        }

        Ok(QualifiedClassDefinition {
            entity: class,
            enclosing: prefix_scope_node,
            parent,
        })
    }

    pub(in super::super) fn explicit_member_class(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        owner: &'a Scope,
        scope: &'a Scope,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        let entity_ref = entity.as_ref();
        let Some(facts) = entity_ref.templ.get() else {
            return Err(self.error(
                location,
                Message::new(
                    c"an explicit specialization names no member class of a class template specialization",
                ),
            ));
        };
        if !Self::instance_class(Some(owner)) {
            return Err(self.error(
                location,
                Message::new(
                    c"an explicit specialization names no member class of a class template specialization",
                ),
            ));
        }
        let member_template = self
            .template_scope_
            .get()
            .is_some_and(|ts| ptr::eq(scope, ts.as_ref()));
        if !member_template && facts.role.get() == TemplateRole::MemberInstance {
            if facts.definition_state.get() != FactState::NotStarted || !entity_ref.scope.is_null()
            {
                return Err(self.error(
                    location,
                    Message::new(
                        c"an explicit specialization after the member class's instantiation",
                    ),
                ));
            }
            facts.explicit_specialization.set(true);
            facts.definition_state.set(FactState::Done);
            return Ok(());
        }
        if !member_template || facts.role.get() != TemplateRole::Template {
            return Err(self.error(
                location,
                Message::new(
                    c"an explicit specialization names no member class of a class template specialization",
                ),
            ));
        }
        facts.explicit_specialization.set(true);
        facts.partials.clear();
        facts.partial_positions.set(0);
        entity_ref.scope.clear();
        Ok(())
    }
    pub(in super::super) fn attribute_alignment(
        &self,
        list: Option<RefNode<'a, Attribute>>,
        scope: Option<ArenaNode<'a, Scope>>,
        packed: Option<&mut bool>,
        no_inline: Option<&mut bool>,
        on_class: bool,
    ) -> Result<u64, AnalyzerFailure> {
        self.attribute_alignment_with_standard(list, scope, packed, no_inline, on_class, None)
    }
}
