use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn class_specialization(
        &self,
        templ: &'a super::super::entity_records_h::ClassEntity,
        templ_node: Option<ArenaNode<'a, super::super::entity_records_h::ClassEntity>>,
        arguments: &TypeList<'a>,
        location: u32,
        fatal: bool,
    ) -> Result<Option<ArenaNode<'a, super::super::entity_records_h::ClassEntity>>, AnalyzerFailure>
    {
        use super::super::analyzer_keys_h::SpecializationKey;
        use super::super::semantic_graph_h::BindingKind;
        let templ_facts = templ.templ.get().must();
        let head = templ_facts.head.get();
        let stand_in = Self::IsStandIn(Some(templ)) || templ_facts.alias_stand_in.get();
        let mut canonical = TypeList::new();
        if stand_in {
            for &arg in arguments.as_slice() {
                crate::compat::cpp_try!(canonical.push(arg.map(Type::canonical_type)));
            }
        } else if !crate::compat::cpp_try!(self.match_template_arguments(
            head.must(),
            arguments.as_slice(),
            &mut canonical,
            fatal,
            location,
            false,
        )) {
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"template arguments that do not match their template's parameters",
                    ),
                ));
            }
            return Ok(None);
        }
        if self.cxx20_.get()
            && !stand_in
            && !crate::compat::cpp_try!(
                self.template_constraints_satisfied(head, &canonical, location)
            )
        {
            if fatal {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"class template constraints are not satisfied"
                    ),
                    false,
                ));
            }
            return Ok(None);
        }
        let own = !stand_in
            && crate::compat::cpp_try!(self.own_arguments(head.must(), canonical.as_slice(),));
        let probe = SpecializationKey {
            primary: ptr::from_ref(templ).cast(),
            arguments: KeySlice::from_slice(canonical.as_slice()),
        };
        if let Some(found) = self.specializations_.find_by(&probe) {
            return Ok(found.downcast::<super::super::entity_records_h::ClassEntity>());
        }
        let templ_node = templ_node.unwrap_or_else(|| {
            self.types_
                .class_node(templ.base.r#type.get().must())
                .must()
        });
        let entity = crate::compat::cpp_try!(self.new_class(
            templ.key.get(),
            templ.base.name.borrow(),
            templ_node.get_same_link(|c| &c.base.owner),
        ));
        let facts = crate::compat::cpp_try!(
            self.class_template_facts(entity, TemplateRole::Specialization)
        );
        facts.set_same_link(|f| &f.pattern, Some(templ_node));
        let stored_arguments =
            crate::compat::cpp_try!(self.arena_.copy_slice(canonical.as_slice()));
        facts.set_nullable_array(|f| &f.argument_record, Some(stored_arguments));
        let mut dependent = stand_in || Self::templated_class(templ.base.owner.get());
        for &arg in canonical.as_slice() {
            dependent = dependent || arg.is_some_and(|ty| self.dependent_type(ty));
        }
        facts.as_ref().dependent.set(dependent);
        entity
            .as_ref()
            .base
            .r#type
            .get()
            .must()
            .dependence
            .set(if dependent { 2 } else { 1 });
        facts.as_ref().primary_arguments.set(own);
        entity.set_cstr_link(
            |c| &c.label,
            templ
                .label
                .as_cstr()
                .map(crate::compat::byte_string::BorrowedCStr::new),
        );
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            templ.base.name.borrow(),
            Some(entity.upcast()),
            entity.as_ref().base.r#type.get(),
        ));
        crate::semantic_graph_h::Binding::set_hidden(binding.as_ref(), true);
        binding.as_ref().key.set(templ.key.get());
        facts.set_same_link(|f| &f.binding, Some(binding));
        let key = SpecializationKey {
            primary: ptr::from_ref(templ).cast(),
            arguments: KeySlice::from_slice(stored_arguments),
        };
        crate::compat::cpp_try!(self.specializations_.insert(&key, &entity.upcast()));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .specializations
                .set(self.graph_.specializations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .specializations
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(Some(entity))
    }
    #[inline(always)]
    pub(in super::super) fn qualifier_arguments_ref(
        &self,
        head: &'a super::super::template_records_h::TemplateHead,
        arguments: &[Option<&'a Type>],
    ) -> Result<u32, AnalyzerFailure> {
        self.qualifier_arguments(self.arena_.own_ref(head), arguments)
    }
    #[inline(always)]
    pub(in super::super) fn qualifier_arguments_node(
        &self,
        head_node: ArenaNode<'a, super::super::template_records_h::TemplateHead>,
        arguments: &[Option<&'a Type>],
    ) -> Result<u32, AnalyzerFailure> {
        self.qualifier_arguments(head_node.as_in_arena(), arguments)
    }
    #[inline(never)]
    pub(in super::super) fn qualifier_arguments(
        &self,
        head_node: crate::compat::arena_h::InArena<
            'a,
            super::super::template_records_h::TemplateHead,
        >,
        arguments: &[Option<&'a Type>],
    ) -> Result<u32, AnalyzerFailure> {
        use super::super::analyzer_keys_h::DefaultKey;
        use super::super::lookup_h::NameLookup;
        use super::super::template_records_h::{HasDefault, Substitution};
        let head = head_node.as_ref();
        let mut count = arguments.len() as u32;
        let params = head.parameter_list();
        let default_scopes = head_node.parallel_c(|h| &h.parameters).must();
        let default_types = head.default_types();
        let default_values = head.default_values();
        while count != 0 {
            let index = count.wrapping_sub(1);
            let idx = index as usize;
            if idx >= params.len()
                || params[idx].pack.get()
                || params[idx].template_template.get()
                || !HasDefault(head, index)
            {
                break;
            }
            let parameters_node = default_scopes.node_at(idx).get_same_link(|l| l).must();
            let parameters = parameters_node.as_ref();
            let ty = default_types[idx].get();
            let syntax = if let Some(t) = ty {
                ptr::from_ref(t).cast()
            } else {
                default_values[idx].ptr().cast()
            };
            let key = DefaultKey {
                r#type: syntax,
                scope: ptr::from_ref(parameters).cast(),
            };
            let unbound = if let Some(known) = self.unbound_defaults_.find(&key) {
                Some(known)
            } else {
                let limit = self.names_.limit();
                let added = self.added_default_ordinal(head, index);
                let ordinal = if added != 0 { added } else { head.ordinal() };
                self.names_.set_limit(if ordinal != 0 {
                    ordinal
                } else {
                    NameLookup::kNoLimit
                });
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_add(1));
                let computed = if let Some(t) = ty {
                    crate::compat::cpp_try!(self.type_id(t, parameters_node))
                } else {
                    let target =
                        crate::compat::cpp_try!(self.argument_target(head, index, arguments));
                    crate::compat::cpp_try!(self.template_value(
                        default_values[idx].node().must(),
                        parameters_node,
                        target,
                        false,
                    ))
                };
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_sub(1));
                self.names_.set_limit(limit);
                if let Some(u) = computed {
                    crate::compat::cpp_try!(self.unbound_defaults_.insert(&key, &u));
                }
                computed
            };
            let Some(unbound) = unbound else {
                break;
            };
            let mut depth = u32::from(params[0].depth.get());
            let mut binding = parameters.bindings.get();
            while let Some(current) = binding {
                if Self::DeclaresParameter(current) {
                    depth = u32::from(
                        current
                            .entity
                            .get_as::<TemplateParameterEntity>()
                            .must()
                            .depth
                            .get(),
                    );
                    break;
                }
                binding = current.next.get();
            }
            let mut bound = if index == 0 || !self.dependent_type(unbound) {
                Some(unbound)
            } else {
                crate::compat::cpp_try!(self.substitute(
                    Some(unbound),
                    &Substitution {
                        depth,
                        arguments: &arguments[..idx],
                        elements: &[],
                        bound_element: None,
                    },
                ))
            };
            let parameter = params[idx];
            let arg_canonical = arguments[idx].must().canonical_type();
            if let Some(b) = bound
                && !ptr::eq(b.canonical_type(), arg_canonical)
                && parameter.non_type.get()
                && b.kind == TypeKind::Value
            {
                let mut preceding = TypeList::new();
                for &a in &arguments[..idx] {
                    crate::compat::cpp_try!(preceding.push(a));
                }
                bound = crate::compat::cpp_try!(self.converted_value(
                    parameter,
                    Some(b),
                    &preceding,
                    false,
                    0,
                    None,
                ));
            }
            if bound.is_none_or(|b| !ptr::eq(b.canonical_type(), arg_canonical)) {
                break;
            }
            count = count.wrapping_sub(1);
        }
        Ok(count)
    }
    #[inline(never)]
    pub(in super::super) fn qualifying_template(
        &self,
        decl: Node<'a, super::super::ast_declarations_h::Decl>,
        scope: ArenaNode<'a, Scope>,
        mut named: Option<&mut Option<ArenaNode<'a, Scope>>>,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        use super::super::ast_names_h::NameComponentKind;
        use super::super::declaration_records_h::NamePrefix;
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        let scope_ref = scope.as_ref();
        if let Some(out) = named.as_deref_mut() {
            *out = None;
        }
        let Some(name) = NameDeclared(Some(decl)) else {
            return Ok(None);
        };
        if !name.qualified() {
            return Ok(None);
        }
        let (mut prefix, mut prefix_scope_node) = if name.global {
            let global_node = self.graph_.global_node().must();
            let global = global_node.as_graph_ref();
            (
                NamePrefix {
                    scope: Some(global),
                    entity: global.get().entity.handle(),
                    dependent: None,
                },
                Some(global_node),
            )
        } else {
            (NamePrefix::empty(), None)
        };
        let mut owner: Option<&'a ClassEntity> = None;
        let mut heads = u32::MAX;
        if super::super::ast_declarations_h::IsTemplateDeclaration(decl.kind) {
            heads = 0;
            let mut current = Some(scope_ref);
            while let Some(cur) = current
                && cur.kind == ScopeKind::TemplateParameters
            {
                heads = heads.wrapping_add(1);
                current = cur.parent.get();
            }
        }
        let components = name.get().components.as_slice();
        for component in &components[..components.len().saturating_sub(1)] {
            if component.kind != NameComponentKind::Identifier {
                return Ok(owner);
            }
            let ident = component.identifier().must();
            let result = if prefix.entity.is_none() {
                crate::compat::cpp_try!(self.names_.unqualified(
                    scope_ref,
                    ident,
                    LookupFilter::Prefix,
                ))
            } else {
                crate::compat::cpp_try!(self.lookup_in(&prefix, ident, LookupFilter::Prefix))
            };
            let Some(binding) = result.binding.filter(|_| !result.ambiguous) else {
                return Ok(owner);
            };
            if binding.kind == BindingKind::Namespace || binding.kind == BindingKind::NamespaceAlias
            {
                prefix = crate::compat::cpp_try!(
                    self.scope_of_binding(binding.as_ref(), component.location)
                );
                prefix_scope_node = if binding.kind == BindingKind::Namespace {
                    binding
                        .get_same_link(|b| &b.entity)
                        .and_then(|e| {
                            e.downcast::<super::super::entity_records_h::NamespaceEntity>()
                        })
                        .and_then(|n| n.get_same_link(|n| &n.scope))
                } else {
                    None
                };
                continue;
            }
            let mut cls_ref: Option<&'a ClassEntity> = None;
            let mut cls_entity: Option<GraphRef<'a, Entity>> = None;
            let mut cls_node: Option<ArenaNode<'a, ClassEntity>> = None;
            if binding.kind == BindingKind::Type
                && let Some(c) = binding
                    .get_same_link(|b| &b.entity)
                    .and_then(|e| e.downcast::<ClassEntity>())
            {
                cls_ref = Some(c.as_ref());
                cls_entity = Some(c.as_graph_ref().upcast());
                cls_node = Some(c);
            }
            if binding.kind == BindingKind::TypeAlias
                && !component.has_arguments
                && let Some(ty) = binding.as_ref().r#type.get()
                && ty.unqualified_type().kind == TypeKind::Class
                && let Some(c) = ty
                    .unqualified_type()
                    .entity
                    .handle()
                    .and_then(|e| e.downcast::<ClassEntity>())
            {
                cls_ref = Some(c.get());
                cls_entity = Some(c.upcast());
                cls_node = None;
            }
            if cls_ref.is_some() && component.has_arguments {
                let Some(templ) = Self::class_template_of(cls_entity) else {
                    return Ok(owner);
                };
                if templ.templ.get().is_none_or(|t| t.head.is_null()) {
                    return Ok(owner);
                }
                cls_ref = Some(templ);
                cls_entity = templ.scope.get().and_then(|s| s.entity.handle());
                if !cls_node.is_some_and(|n| ptr::eq(n.as_ref(), templ)) {
                    cls_node = None;
                }
                let complete_heads =
                    !super::super::ast_declarations_h::IsTemplateDeclaration(decl.kind);
                let specialization = if self.explicit_specialization_.get() || complete_heads {
                    crate::compat::cpp_try!(self.named_specialization(templ, component, scope))
                } else {
                    None
                };
                if let Some(specialization) = specialization {
                    cls_ref = Some(specialization.as_ref());
                    cls_entity = Some(specialization.as_graph_ref().upcast());
                    cls_node = Some(specialization);
                } else {
                    if heads == 0 {
                        return Ok(owner);
                    }
                    heads = heads.wrapping_sub(1);
                    owner = Some(templ);
                    if let Some(partial) =
                        crate::compat::cpp_try!(self.named_partial(templ, component, scope))
                    {
                        owner = Some(partial.as_ref());
                        cls_ref = Some(partial.as_ref());
                        cls_entity = Some(partial.as_graph_ref().upcast());
                        cls_node = Some(partial);
                    }
                }
            }
            let Some(cls_scope) = cls_ref.and_then(|c| c.scope.handle()) else {
                return Ok(owner);
            };
            prefix_scope_node = cls_node.and_then(|c| c.get_same_link(|c| &c.scope));
            prefix = NamePrefix {
                scope: Some(cls_scope),
                entity: cls_entity.or_else(|| cls_scope.get().entity.handle()),
                dependent: None,
            };
        }
        if let Some(out) = named {
            *out = prefix_scope_node.or_else(|| prefix.scope.map(|s| self.arena_.own_graph(s)));
        }
        Ok(owner)
    }
    pub(in super::super) fn named_specialization(
        &self,
        templ: &'a ClassEntity,
        component: &'a super::super::ast_names_h::NameComponent,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let mut given = TypeList::new();
        self.template_depth_
            .set(self.template_depth_.get().wrapping_add(1));
        let head_node = self
            .types_
            .class_node(templ.base.r#type.get().must())
            .must()
            .get_same_link(|c| &c.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let head = head_node.as_ref();
        crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut given,
            Some(head),
            None,
        ));
        crate::compat::cpp_try!(self.default_template_arguments(
            head_node,
            &mut given,
            component.location,
            None,
        ));
        self.template_depth_
            .set(self.template_depth_.get().wrapping_sub(1));
        for &arg in given.as_slice() {
            if arg.is_some_and(|ty| self.dependent_type(ty)) {
                return Ok(None);
            }
        }
        let mut canonical = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            given.as_slice(),
            &mut canonical,
            false,
            component.location,
            false,
        )) {
            return Ok(None);
        }
        let specialization = crate::compat::cpp_try!(self.class_specialization_ref(
            templ,
            &canonical,
            component.location,
            false,
        ));
        Ok(
            if let Some(specialization) = specialization
                && crate::compat::cpp_try!(self.require_complete(Some(specialization.as_ref())))
            {
                Some(specialization)
            } else {
                None
            },
        )
    }
    #[inline(never)]
    pub(in super::super) fn member_template_home(
        &self,
        decl: Node<'a, super::super::ast_declarations_h::TemplateDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, Scope>>, AnalyzerFailure> {
        let inner = decl.get().declaration.get().must();
        if super::super::ast_declarations_h::IsTemplateDeclaration(inner.kind) {
            return Ok(None);
        }
        let Some(name) = NameDeclared(Some(inner)) else {
            return Ok(None);
        };
        if !name.qualified() {
            return Ok(None);
        }
        let mut heads = 1u32;
        let mut current = Some(scope.as_ref());
        while let Some(cur) = current
            && cur.kind == ScopeKind::TemplateParameters
        {
            heads = heads.wrapping_add(1);
            current = cur.parent.get();
        }
        let mut ids = 0u32;
        let components = name.get().components.as_slice();
        for component in &components[..components.len().saturating_sub(1)] {
            ids = ids.wrapping_add(u32::from(component.has_arguments));
        }
        let specialized = if self.explicit_specialization_.get() {
            self.specialization_levels_.get()
        } else {
            0
        };
        if heads.wrapping_add(specialized) <= ids {
            return Ok(None);
        }
        let mut home = None;
        crate::compat::cpp_try!(self.qualifying_template(inner, scope, Some(&mut home)));
        Ok(home)
    }
    pub(in super::super) fn named_partial(
        &self,
        templ: &'a ClassEntity,
        component: &'a super::super::ast_names_h::NameComponent,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, ClassEntity>>, AnalyzerFailure> {
        let templ_facts = templ.templ.get().must();
        if templ_facts.partials.is_null() && templ_facts.partial_positions.get() == 0 {
            return Ok(None);
        }
        let mut given = TypeList::new();
        self.template_depth_
            .set(self.template_depth_.get().wrapping_add(1));
        let head_node = self
            .types_
            .class_node(templ.base.r#type.get().must())
            .must()
            .get_same_link(|c| &c.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let head = head_node.as_ref();
        crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut given,
            Some(head),
            None,
        ));
        crate::compat::cpp_try!(self.default_template_arguments(
            head_node,
            &mut given,
            component.location,
            None,
        ));
        self.template_depth_
            .set(self.template_depth_.get().wrapping_sub(1));
        let mut canonical = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            given.as_slice(),
            &mut canonical,
            false,
            component.location,
            false,
        )) {
            return Ok(None);
        }
        // A second template head belongs to the member. The enclosing
        // head already selected its partial, including its constraints.
        let enclosing = self.cxx20_.get()
            && scope
                .parent
                .get()
                .is_some_and(|s| s.kind == ScopeKind::TemplateParameters)
            && self.template_owner_.get().is_some_and(|owner| {
                owner.as_ref().templ.get().is_some_and(|facts| {
                    facts.role.get() == TemplateRole::Partial && ptr::eq(facts.pattern.ptr(), templ)
                })
            });
        self.partial_of_arguments(templ, canonical.as_slice(), scope, !enclosing)
    }
    #[inline(never)]
    pub(in super::super) fn declare_member_instance(
        &self,
        _specifier: Option<RefNode<'a, ClassSpecifier>>,
        name: RefNode<'a, super::super::ast_names_h::Name>,
        key: super::super::token_kind_h::TokenKind,
        where_: ArenaNode<'a, Scope>,
        out: &mut super::super::declaration_records_h::Specifiers<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::ast_names_h::NameComponentKind;
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        let last = name.get().last_component();
        if name.qualified() || last.has_arguments || last.kind != NameComponentKind::Identifier {
            return Ok(false);
        }
        let owner_node = where_
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<ClassEntity>();
        let owner = owner_node.as_ref();
        let owner_templ = owner.templ.get().must();
        let owner_pattern = owner_templ
            .partial
            .get()
            .or_else(|| owner_templ.pattern.get());
        let Some(owner_pattern_scope) = owner_pattern.and_then(|p| p.scope.get()) else {
            return Ok(false);
        };
        let ident = last.identifier().must();
        let found = crate::compat::cpp_try!(self.names_.own(
            owner_pattern_scope,
            ident,
            LookupFilter::Elaborated,
        ));
        let Some(binding) = found.binding else {
            return Ok(false);
        };
        let Some(pattern_node) = binding
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<ClassEntity>)
        else {
            return Ok(false);
        };
        let pattern = pattern_node.as_ref();
        if pattern
            .templ
            .get()
            .is_none_or(|t| t.role.get() != TemplateRole::Pattern)
        {
            return Ok(false);
        }
        let entity_node: ArenaNode<'a, ClassEntity>;
        let entry = self.names_.find(where_.as_ref(), ident);
        if let Some(tag) = entry.and_then(|entry| entry.tag)
            && let Some(existing) = tag
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<ClassEntity>)
        {
            entity_node = existing;
        } else {
            crate::compat::cpp_try!(self.check_type_name_conflict(
                where_.as_ref(),
                ident,
                None,
                name.location,
            ));
            let new_entity =
                crate::compat::cpp_try!(self.new_class(key, Some(ident), Some(where_)));
            let facts = crate::compat::cpp_try!(
                self.class_template_facts(new_entity, TemplateRole::MemberInstance)
            );
            facts.set_same_link(|f| &f.pattern, Some(pattern_node));
            facts.set_same_link(|f| &f.enclosing, Some(owner_node));
            entity_node = new_entity;
        }
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Type,
            Some(ident),
            Some(entity_node.upcast()),
            entity_node.as_ref().base.r#type.get(),
        ));
        binding.as_ref().key.set(key);
        Self::print_in_node(where_, binding);
        crate::compat::cpp_try!(self.declare_in(where_, binding));
        out.declared_binding = Some(binding);
        out.declared = Some(entity_node.upcast());
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn declare_member_enum_instance(
        &self,
        entity: ArenaNode<'a, EnumEntity>,
        owner: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        let owner_templ = owner.templ.get().must();
        let pattern_class = owner_templ
            .partial
            .get()
            .or_else(|| owner_templ.pattern.get());
        let found = pattern_class.and_then(|c| c.scope.get()).and_then(|s| {
            self.names_
                .find(s, entity.as_ref().base.name.borrow().must())
        });
        let Some(tag) = found.and_then(|entry| entry.tag) else {
            return Ok(());
        };
        let Some(pattern_node) = tag
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<EnumEntity>)
        else {
            return Ok(());
        };
        let pattern = pattern_node.as_ref();
        let defined_out_of_class = pattern.templ.get().is_some_and(|t| !t.definition.is_null());
        if pattern.defined.get() && !defined_out_of_class {
            return Ok(());
        }
        let facts = crate::compat::cpp_try!(self.enum_template_facts(entity));
        facts.set_same_link(|f| &f.pattern, Some(pattern_node));
        facts.set_link_ref(|f| &f.enclosing, Some(owner));
        if defined_out_of_class {
            if owner.complete.get() {
                crate::compat::cpp_try!(self.instantiate_member_enum(entity));
            } else {
                crate::compat::cpp_try!(self.pending_member_enums_.push(entity));
            }
            return Ok(());
        }
        let pattern_facts = crate::compat::cpp_try!(self.enum_template_facts(pattern_node));
        facts.set_link_graph(|f| &f.next, pattern_facts.as_ref().waiting.handle());
        pattern_facts.set_link(|f| &f.waiting, Some(entity));
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn instantiate_member_enum(
        &self,
        entity: ArenaNode<'a, EnumEntity>,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let facts_node = entity.get_same_link(|e| &e.templ).must();
        let facts = facts_node.as_ref();
        let pattern_node = facts_node
            .get_same_link(|f| &f.pattern)
            .must()
            .get_same_link(|e| &e.templ)
            .must();
        let pattern = pattern_node.as_ref();
        let owner = facts.enclosing.get().must();
        if entity_ref.defined.get() {
            return Ok(());
        }
        let lookup = if entity_ref.scoped.get() {
            entity.get_same_link(|e| &e.scope).must()
        } else {
            self.arena_.own_graph(owner.scope.handle().must())
        };
        let declaration = self
            .names_
            .find(
                owner.scope.get().must(),
                entity_ref.base.name.borrow().must(),
            )
            .must()
            .tag
            .map(ArenaNode::as_ref);
        let values = if let Some(params) = pattern_node.get_same_link(|p| &p.parameters) {
            crate::compat::cpp_try!(self.outside_frames(Some(params), &[], owner, lookup, None,))
        } else {
            lookup
        };
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(values.as_ref())));
        let packs = expander.get();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let copy = crate::compat::cpp_try!(
            cloner
                .enum_specifier(pattern.definition.ref_node())
                .map_err(|e| match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                })
        )
        .must();
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            owner.templ.get().must().depth.get().wrapping_add(1),
            copy.location,
        ));
        InstantiationContext::with(self, depth, false, pattern.definition_ordinal.get(), || {
            self.enumerators(entity, copy, declaration, Some(lookup), lookup, values)
        })
    }
    #[inline(never)]
    pub(in super::super) fn instantiate_variable(
        &self,
        entity: &'a VariableEntity,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::ast_expressions_h::ExprKind;
        use super::super::ast_types_h::InitializerKind;
        if entity.initializer_pending().get() && entity.is_static.get() {
            self.instantiate_member_initializer(
                self.arena_.own_graph(self.arena_.graph_of(entity)),
            )?;
        }
        let Some(facts) = entity.templ.get() else {
            return Ok(entity.defined.get());
        };
        if facts.pattern.is_null() {
            return Ok(entity.defined.get());
        }
        if facts.argument_types().is_some() {
            return self.instantiate_variable_specialization_ref(entity);
        }
        if facts.state.get() != FactState::NotStarted {
            return Ok(facts.state.get() == FactState::Done);
        }
        let entity_in = self.arena_.own_ref(entity);
        let facts_node = entity_in.get_same_link(|v| &v.templ).must();
        let mut defined = facts_node.get_same_link(|f| &f.pattern);
        while let Some(d) = defined
            && !d.as_ref().defined.get()
        {
            defined = crate::compat::cpp_try!(self.outside_pattern_variable(d.as_ref()));
        }
        let Some(defined_node) = defined else {
            return Ok(false);
        };
        let defined = defined_node.as_ref();
        let Some(pattern_node) = defined_node.get_same_link(|v| &v.templ) else {
            return Ok(false);
        };
        let pattern = pattern_node.as_ref();
        facts.state.set(FactState::InProgress);
        let owner_node = entity_in.get_same_link(|v| &v.base.owner).must();
        let owner = owner_node.as_ref();
        let scope: ArenaNode<'a, Scope> =
            if let Some(params) = pattern_node.get_same_link(|p| &p.parameters) {
                crate::compat::cpp_try!(self.outside_frames(
                    Some(params),
                    &[],
                    owner.entity.get_as::<ClassEntity>().must(),
                    owner_node,
                    pattern.scope.get(),
                ))
            } else {
                owner_node
            };
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(scope.as_ref())));
        let packs = expander.get();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let initializer =
            crate::compat::cpp_try!(cloner.initializer(pattern.initializer.ref_node()).map_err(
                |e| match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                }
            ));
        let instance = owner.entity.get_as::<ClassEntity>().must();
        let mut limit = pattern.definition_ordinal.get();
        let templ = instance.templ.get().must();
        let source = templ.partial.get().or_else(|| templ.pattern.get());
        if limit == 0
            && let Some(src_templ) = source.and_then(|s| s.templ.get())
        {
            limit = src_templ.definition_ordinal().get();
        }
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            templ.depth.get().wrapping_add(1),
            pattern.location().get(),
        ));
        crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            false,
            limit,
            || -> Result<(), AnalyzerFailure> {
                entity.defined.set(true);
                self.expression_scope_.set(Some(scope));
                let declared = defined.base.r#type.get().must();
                let cur_ty = entity.base.r#type.get().must();
                if cur_ty.kind == TypeKind::Array
                    && cur_ty.bound == 0
                    && cur_ty.owner.is_null()
                    && declared.kind == TypeKind::Array
                    && (declared.bound != 0 || !declared.owner.is_null())
                {
                    let mut bound = declared.bound;
                    if bound == 0
                        && let Some(pat_bound) = pattern.bound.node()
                    {
                        let copy =
                            crate::compat::cpp_try!(cloner.expr(Some(pat_bound)).map_err(|e| {
                                match e.into_kind() {
                                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                                    CloneFailureKind::Expansion(e) => e,
                                }
                            }))
                            .must();
                        bound = crate::compat::cpp_try!(self.array_bound(copy, scope, None, None,));
                    }
                    if bound != 0 {
                        let arr = crate::compat::cpp_try!(self.types_.array(
                            cur_ty.element_type().must(),
                            bound,
                            None,
                        ));
                        entity_in.set_link_ref(|v| &v.base.r#type, Some(arr));
                    }
                }
                if let Some(init) = initializer {
                    let mut ty = crate::compat::cpp_try!(self.complete_array_from_initializer(
                        entity.base.r#type.get().must(),
                        Some(init.get()),
                        true,
                    ));
                    let entity_node = {
                        let mut found = None;
                        let mut binding = owner_node.get_same_link(|s| &s.bindings);
                        while let Some(b) = binding {
                            if let Some(h) = b.get_same_link(|b| &b.entity)
                                && ptr::eq(h.as_ref(), &entity.base)
                                && let Some(v) = h.downcast::<VariableEntity>()
                            {
                                found = Some(v);
                                break;
                            }
                            binding = b.get_same_link(|b| &b.next);
                        }
                        found.must()
                    };
                    crate::compat::cpp_try!(self.initialize_variable(
                        entity_node,
                        ty,
                        init.get(),
                        scope,
                        pattern.location().get(),
                    ));
                    if ty.kind == TypeKind::Array
                        && ty.bound == 0
                        && ty.owner.is_null()
                        && (init.kind == InitializerKind::Assign
                            || init.kind == InitializerKind::Braced)
                        && let Some(expr) = init.get().expression.get()
                        && expr.kind == ExprKind::BracedInit
                    {
                        ty = expr.get().facts.get().must().r#type.get().must();
                    }
                    entity_in.set_link_ref(|v| &v.base.r#type, Some(ty));
                    crate::compat::cpp_try!(self.record_constant_initializer(
                        entity_in,
                        Some(init.get()),
                        Some(scope),
                    ));
                } else if entity.constant.get() != ConstantState::Value
                    && !entity.is_constexpr.get()
                    && entity.member_initializer.is_null()
                {
                    crate::compat::cpp_try!(self.default_initialize(
                        entity,
                        entity.base.r#type.get().must(),
                        pattern.location().get(),
                    ));
                    if entity.is_constinit().get() {
                        crate::compat::cpp_try!(self.record_constant_initializer(
                            entity_in,
                            None,
                            Some(scope),
                        ));
                    }
                }
                crate::compat::cpp_try!(self.check_destruction(
                    entity.base.r#type.get().must(),
                    scope.as_ref(),
                    pattern.location().get(),
                ));
                Ok(())
            },
        ));
        facts_node.set_link_ref_node(|f| &f.initializer, initializer);
        facts_node.set_same_link(|f| &f.scope, Some(scope));
        facts.state.set(FactState::Done);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .instantiated_variables
                .set(self.graph_.instantiated_variables.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .instantiated_variables
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn explicit_instantiation(
        &self,
        decl: Node<'a, super::super::ast_declarations_h::ExplicitInstantiationDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_declarations_h::{ClassDecl, DeclKind, SimpleDecl};
        use super::super::ast_types_h::{DeclSpecKind, DeclSpecifier};
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        use super::super::token_kind_h::TokenKind;
        let inner = decl.get().declaration.get().must();
        // Kind Simple exactly, as the C++ tests: a bit-field declaration (kind
        // BitField) shares SimpleDecl's record and is no simple declaration.
        let simple = if inner.kind == DeclKind::Simple {
            inner.downcast::<SimpleDecl>()
        } else {
            None
        };
        if simple.is_some_and(|decl| decl.declarators.len() > 1) {
            return Err(Self::error(
                self,
                decl.base_.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation must declare a single entity",
                ),
            ));
        }
        let specifier: Option<&DeclSpecifier> = if let Some(class) = inner.downcast::<ClassDecl>() {
            Some(&class.get().specifier)
        } else if let Some(simple) = simple
            && simple.declarators.is_empty()
            && simple.specifiers.len() == 1
        {
            simple
                .get()
                .specifiers
                .get(0)
                .filter(|specifier| specifier.kind == DeclSpecKind::Elaborated)
        } else {
            None
        };
        let Some(specifier) = specifier else {
            return self.explicit_function_instantiation(decl, scope);
        };
        let name = if specifier.kind == DeclSpecKind::Elaborated {
            specifier.name().map(|node| node.get())
        } else {
            None
        };
        let Some(name) =
            name.filter(|name| name.last_component().has_arguments || name.qualified())
        else {
            return Err(Self::error(
                self,
                inner.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation names a class template specialization",
                ),
            ));
        };
        if crate::compat::cpp_try!(self.alias_template_id(name, scope)) {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation names an alias template specialization",
                ),
            ));
        }
        let saved_deferral = self.access_deferral_.get();
        let pending = self.pending_access_.len();
        self.access_deferral_.set(if self.semantic() {
            Some(scope.as_ref())
        } else {
            None
        });
        let result =
            crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Elaborated,));
        self.pending_access_.truncate(pending);
        self.access_deferral_.set(saved_deferral);
        let binding = result.binding.must();
        let Some(class_handle) = (binding.kind == BindingKind::Type)
            .then(|| {
                binding
                    .as_ref()
                    .entity
                    .handle()
                    .and_then(|e| e.downcast::<ClassEntity>())
            })
            .flatten()
        else {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation names a class template specialization",
                ),
            ));
        };
        let class = class_handle.get();
        let role = if name.last_component().has_arguments {
            TemplateRole::Specialization
        } else {
            TemplateRole::MemberInstance
        };
        let Some(template) = class
            .templ
            .get()
            .filter(|template| template.role.get() == role)
        else {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation names a class template specialization or a member class of one",
                ),
            ));
        };
        if (specifier.keyword == TokenKind::KW_UNION) != (class.key.get() == TokenKind::KW_UNION) {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"class-key does not agree with the template's",
                ),
            ));
        }
        let here = self.declaration_scope(scope.as_ref());
        let home = template.pattern.get().must().base.owner.get();
        let mut placed = if name.qualified() {
            Self::encloses(Some(here), home)
        } else {
            home.is_some_and(|h| ptr::eq(here, h))
        };
        let mut s = home;
        while !placed
            && !name.qualified()
            && let Some(owner) = s
            && owner.kind == ScopeKind::Namespace
            && owner
                .entity
                .get_as::<super::super::entity_records_h::NamespaceEntity>()
                .must()
                .is_inline
                .get()
        {
            placed = owner.parent.get().is_some_and(|p| ptr::eq(p, here));
            s = owner.parent.get();
        }
        if !placed {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"an explicit instantiation outside its template's namespace",
                ),
            ));
        }
        if let Some(simple) = simple {
            self.visibility_attributes(class_handle.upcast(), simple.get().attributes.get(), true)?;
        }
        if !crate::compat::cpp_try!(self.require_complete(Some(class))) {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"explicit instantiation of an undefined class template",
                ),
            ));
        }
        let template = class.templ.get().must();
        if decl.is_extern {
            if template.explicit_instantiation.get() {
                return Err(Self::error(
                    self,
                    name.location,
                    super::super::analyzer_h::Message::new(
                        c"an explicit instantiation declaration after the definition",
                    ),
                ));
            }
            if !template.explicit_specialization.get() {
                template.extern_instantiation.set(true);
            }
            return Ok(());
        }
        if template.explicit_instantiation.get() {
            return Err(Self::error(
                self,
                name.location,
                super::super::analyzer_h::Message::new(
                    c"a specialization explicitly instantiated twice",
                ),
            ));
        }
        template.explicit_instantiation.set(true);
        self.explicitly_instantiate_members(class)
    }
    pub(in super::super) fn explicitly_instantiate_members(
        &self,
        cls: &'a ClassEntity,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::function_records_h::pattern_view;
        use super::super::semantic_graph_h::BindingKind;
        let cls_templ = cls.templ.get().must();
        if !cls_templ.explicit_specialization.get() {
            crate::compat::cpp_try!(self.explicit_class_instantiations_.push(cls));
        }
        let cls_scope = cls.scope.get().must();
        let mut binding = cls_scope.bindings.get();
        while let Some(current) = binding {
            if let Some(member) = current.entity.handle()
                && !ptr::eq(member.as_ptr(), ptr::from_ref(cls).cast())
                && member.owner.get().is_some_and(|o| ptr::eq(o, cls_scope))
            {
                if current.kind == BindingKind::Function {
                    let function = member.cast::<FunctionEntity>().get();
                    if cls_templ.explicit_specialization.get() && !function.instantiated.get() {
                        function.explicit_instantiation.set(true);
                    } else if let Some(pattern) = pattern_view(function)
                        && function.instantiated.get()
                        && !function.explicit_instantiation.get()
                        && pattern.defined.get()
                        && !function.defaulted.get()
                        && !Self::Excluded(function)
                    {
                        function.explicit_instantiation.set(true);
                        crate::compat::cpp_try!(self.explicit_instantiations_.push(function));
                    }
                } else if current.kind == BindingKind::Variable {
                    let variable = member.cast::<VariableEntity>().get();
                    if let Some(facts) = variable.templ.get()
                        && facts.pattern.get().is_some_and(|p| p.defined.get())
                        && crate::compat::cpp_try!(self.instantiate_variable(variable))
                    {
                        facts.explicit_definition.set(true);
                        if !facts.demanded.get() {
                            facts.demanded.set(true);
                            crate::compat::cpp_try!(self.demanded_variables_.push(variable));
                        }
                    }
                } else if current.kind == BindingKind::Type
                    && let Some(nested) = member.downcast::<ClassEntity>()
                {
                    let nested = nested.get();
                    if nested
                        .templ
                        .get()
                        .is_some_and(|t| t.role.get() == TemplateRole::MemberInstance)
                        && crate::compat::cpp_try!(self.require_complete(Some(nested)))
                    {
                        crate::compat::cpp_try!(self.explicitly_instantiate_members(nested));
                    }
                }
            }
            binding = current.next.get();
        }
        Ok(())
    }
    pub(super) fn function_entity_handle(
        &self,
        function: &'a FunctionEntity,
    ) -> GraphRef<'a, FunctionEntity> {
        use super::super::analyzer_keys_h::SpecializationKey;
        if let Some(handle) = function
            .scope
            .get()
            .and_then(|s| s.entity.handle())
            .and_then(|e| e.downcast::<FunctionEntity>())
            && ptr::eq(handle.get(), function)
        {
            return handle;
        }
        if let Some(primary) = function.primary.get()
            && let Some(templ) = function.templ.get()
            && !templ.arguments.as_ptr().is_null()
        {
            let key = SpecializationKey {
                primary: ptr::from_ref(primary).cast(),
                arguments: KeySlice::from_slice(refs_as_opt_refs(templ.argument_list())),
            };
            if let Some(found) = self
                .specializations_
                .find_by(&key)
                .and_then(|node| node.as_graph_ref().downcast::<FunctionEntity>())
                && ptr::eq(found.get(), function)
            {
                return found;
            }
        }
        if let Some(owner) = function.base.owner.get() {
            if let Some(name) = function.base.name.borrow()
                && let Some(entry) = self.names_.find(owner, name)
            {
                let mut fnode = entry.functions.map(ArenaNode::as_ref);
                while let Some(node) = fnode {
                    if let Some(handle) = node
                        .binding
                        .get()
                        .and_then(|b| b.entity.handle())
                        .and_then(|e| e.downcast::<FunctionEntity>())
                        && ptr::eq(handle.get(), function)
                    {
                        return handle;
                    }
                    fnode = node.next.get();
                }
            }
            let mut binding = owner.bindings.get();
            while let Some(b) = binding {
                if let Some(handle) = b
                    .entity
                    .handle()
                    .and_then(|e| e.downcast::<FunctionEntity>())
                    && ptr::eq(handle.get(), function)
                {
                    return handle;
                }
                binding = b.next.get();
            }
        }
        if let Some(demanding) = self.demanding_.get()
            && ptr::eq(demanding.as_ref(), function)
        {
            return demanding.as_graph_ref();
        }
        for i in (0..self.selected_specializations_.len()).rev() {
            let candidate = self.selected_specializations_.at(i);
            if ptr::eq(candidate.as_ref(), function) {
                return candidate.as_graph_ref();
            }
        }
        for i in (0..self.inherited_specializations_.len()).rev() {
            let candidate = self.inherited_specializations_.at(i).inheriting;
            if ptr::eq(candidate.as_ref(), function) {
                return candidate.as_graph_ref();
            }
        }
        panic!("could not recover GraphRef<FunctionEntity>")
    }
    pub(in super::super) fn default_argument(
        &self,
        function: &'a FunctionEntity,
        index: u32,
    ) -> Result<Option<Node<'a, super::super::ast_expressions_h::Expr>>, AnalyzerFailure> {
        if function.default_arguments.is_null() {
            return Ok(None);
        }
        let Some(pattern) = function.default_arguments.as_slice()[index as usize].node() else {
            return Ok(None);
        };
        if !pattern.facts.is_null() {
            crate::compat::cpp_try!(self.use_default_argument(pattern));
            return Ok(Some(pattern));
        }
        let node = self.function_node(function);
        crate::compat::cpp_try!(self.instantiate_default_argument(node, index));
        Ok(function.default_arguments.as_slice()[index as usize].node())
    }
    #[inline(never)]
    pub(in super::super) fn instantiate_default_argument(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        index: u32,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::analysis_records_h::BodyContext;
        use super::super::ast_expressions_h::ExprKind;
        use super::super::function_records_h::pattern_view;
        let func = function.as_ref();
        let primary_node = function.get_same_link(|f| &f.primary);
        let Some(pattern) = func.default_arguments.as_slice()[index as usize].node() else {
            return Ok(());
        };
        if !pattern.facts.is_null() {
            return self.use_default_argument(pattern);
        }
        let frame: ArenaNode<'a, Scope>;
        let mut copy = pattern;
        let mut limit = 0u32;
        if let Some(primary_node) = primary_node
            && let Some(func_templ) = func.templ.get()
            && !func_templ.arguments.as_ptr().is_null()
            && let Some(head_node) = primary_node
                .get_same_link(|f| &f.templ)
                .and_then(|t| t.get_same_link(|t| &t.head))
            && let Some(parameters_node) = head_node.get_same_link(|h| &h.argument_defaults)
        {
            let head = head_node.as_ref();
            let defaults = self.default_argument_scope(pattern, None);
            let args_slice = refs_as_opt_refs(func_templ.argument_list());
            frame = if let Some(defaults) = defaults {
                crate::compat::cpp_try!(self.substituted_scope(
                    defaults,
                    &super::super::template_records_h::Substitution {
                        depth: u32::from(head.parameter_list()[0].depth.get()),
                        arguments: args_slice,
                        elements: &[],
                        bound_element: None,
                    },
                    None,
                    Some(func),
                ))
            } else {
                crate::compat::cpp_try!(self.instantiation_frame(
                    parameters_node,
                    args_slice,
                    parameters_node.get_same_link(|s| &s.parent).must(),
                    None,
                    None,
                ))
            };
            let mut expander =
                crate::compat::cpp_try!(FrameExpander::new(self, Some(frame.as_ref())));
            let packs = expander.get();
            let mut cloner =
                SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
            copy =
                crate::compat::cpp_try!(cloner.expr(Some(pattern)).map_err(
                    |e| match e.into_kind() {
                        CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                        CloneFailureKind::Expansion(e) => e,
                    }
                ))
                .must();
            limit = head.ordinal();
        } else if Self::instance_class(func.base.owner.get()) {
            let owner_node = function.get_same_link(|f| &f.base.owner);
            frame = self.default_argument_scope(pattern, owner_node).must();
            if let Some(pat) = pattern_view(func) {
                limit = Self::class_definition_context(pat.base.owner.get());
            }
        } else {
            return Ok(());
        }
        let parameter = func.base.r#type.get().must().canonical_type().param_list()[index as usize];
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            copy.location,
        ));
        crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            false,
            limit,
            || -> Result<(), AnalyzerFailure> {
                let mut body = BodyContext::zeroed();
                if func.is_consteval().get() {
                    body.closure_context = Some(function.as_graph_ref().upcast());
                }
                if func
                    .base
                    .owner
                    .get()
                    .is_some_and(|o| ptr::eq(frame.as_ref(), o) || o.kind == ScopeKind::Class)
                {
                    body.closure_context = Some(function.as_graph_ref().upcast());
                    body.default_argument = index;
                }
                body.default_argument_parent = Some(self.declaration_scope_node(frame));
                self.with_body_context(body, || -> Result<(), AnalyzerFailure> {
                    let saved_defaults = self.default_argument_scope_.get();
                    self.default_argument_scope_.set(Some(frame.as_ref()));
                    self.expression_scope_.set(Some(frame));
                    if copy.kind == ExprKind::BracedInit {
                        crate::compat::cpp_try!(self.list_argument(
                            copy.cast(),
                            parameter,
                            frame,
                            copy.location,
                        ));
                    } else {
                        crate::compat::cpp_try!(self.typed(Some(copy), frame));
                        crate::compat::cpp_try!(self.convert_node(copy, parameter, false, false));
                        let cls = if parameter.is_reference() {
                            None
                        } else {
                            parameter.unqualified_type().class_entity()
                        };
                        if let Some(cls) = cls
                            && crate::compat::cpp_try!(self.same_class_source(cls, copy))
                        {
                            crate::compat::cpp_try!(self.record_copy(
                                cls,
                                (parameter, copy),
                                copy.location,
                                false,
                                None,
                                true,
                            ));
                        }
                    }
                    self.default_argument_scope_.set(saved_defaults);
                    Ok(())
                })
            },
        ));
        function
            .packed_cell_slice(|f| &f.default_arguments)
            .must()
            .set_node(index as usize, Some(copy));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .instantiated_arguments
                .set(self.graph_.instantiated_arguments.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .instantiated_arguments
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(())
    }
    pub(super) fn link_declared_member_patterns(
        &self,
        function: &'a FunctionEntity,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::function_records_h::pattern_view;
        let member = function.primary.get().unwrap_or(function);
        if pattern_view(member).is_some() || !member.primary.is_null() {
            return Ok(());
        }
        let mut i = self.class_instantiations_.len();
        while i != 0 {
            i -= 1;
            let record = self.class_instantiations_.at(i);
            if record.entity.scope.ptr() != member.base.owner.ptr() {
                continue;
            }
            let pattern_scope = record
                .entity
                .get_same_link(|c| &c.templ)
                .and_then(|t| {
                    t.get_same_link(|t| &t.partial)
                        .or_else(|| t.get_same_link(|t| &t.pattern))
                })
                .and_then(|c| c.get_same_link(|c| &c.scope));
            crate::compat::cpp_try!(self.link_member_patterns(
                record.entity.get_same_link(|c| &c.scope),
                pattern_scope,
                record.pattern,
                record.copy,
                record.linked,
                record.declared,
            ));
            let mut updated = self.class_instantiations_.at(i);
            updated.linked = updated.linked.max(updated.declared);
            self.class_instantiations_.set_at(i, updated);
            return Ok(());
        }
        Ok(())
    }
    #[inline(always)]
    pub(in super::super) fn instantiate_definition_ref(
        &self,
        entity: &'a FunctionEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if !entity.instantiated.get() {
            return Ok(entity.defined.get() && !entity.body.is_null());
        }
        if entity.instantiation.get() == FactState::Done
            || entity.instantiation.get() == FactState::InProgress
        {
            return Ok(true);
        }
        self.instantiate_definition(self.function_node(entity))
    }
    #[cold]
    #[inline(never)]
    pub(super) fn instantiate_synthesized_definition(
        &self,
        entity_node: ArenaNode<'a, FunctionEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let entity = entity_node.as_ref();
        entity.instantiation.set(FactState::InProgress);
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            entity.templ.get().must().depth().wrapping_add(1),
            0,
        ));
        crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            false,
            0,
            || -> Result<(), AnalyzerFailure> {
                self.expression_scope_
                    .set(entity_node.get_same_link(|f| &f.base.owner));
                self.default_definition(entity_node, false, 0)
            },
        ));
        entity.instantiation.set(FactState::Done);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .instantiated_functions
                .set(self.graph_.instantiated_functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .instantiated_functions
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(true)
    }
    #[cold]
    #[inline(never)]
    pub(super) fn instantiate_closure_body(
        &self,
        owner_cls: &'a ClassEntity,
        entity_node: ArenaNode<'a, FunctionEntity>,
        parameters: Option<RefNode<'a, super::super::ast_types_h::ParameterClause>>,
        body: RefNode<'a, super::super::ast_declarations_h::FunctionBody>,
        parent: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::analysis_records_h::LambdaFrame;
        let mut frame_owner = LambdaFrame::unsealed();
        if !crate::compat::cpp_try!(self.sealed_frame(owner_cls, &mut frame_owner)) {
            return Ok(false);
        }
        let saved_lambda = self.pending_lambda_.get();
        self.lambda_bodies_
            .set(self.lambda_bodies_.get().wrapping_add(1));
        let body_res = self.with_lambda_frame(frame_owner, |frame_id| {
            self.pending_lambda_.set(Some(frame_id));
            self.function_body(
                entity_node,
                entity_node.as_ref().base.r#type.get().must(),
                parameters,
                body,
                None,
                Some(parent),
            )
        });
        self.pending_lambda_.set(saved_lambda);
        self.lambda_bodies_
            .set(self.lambda_bodies_.get().wrapping_sub(1));
        crate::compat::cpp_try!(body_res);
        if self.lambda_bodies_.get() == 0 {
            crate::compat::cpp_try!(self.captured_.clear());
        }
        Ok(true)
    }
    #[inline(never)]
    pub(in super::super) fn instantiate_definition(
        &self,
        entity_node: ArenaNode<'a, FunctionEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::function_records_h::{pattern_node, pattern_view};
        let entity = entity_node.as_ref();
        if !entity.instantiated.get() {
            return Ok(entity.defined.get() && !entity.body.is_null());
        }
        if entity.instantiation.get() == FactState::Done
            || entity.instantiation.get() == FactState::InProgress
        {
            return Ok(true);
        }
        if !self.class_instantiations_.is_empty() {
            crate::compat::cpp_try!(self.link_declared_member_patterns(entity));
        }
        let copied_owner = if entity
            .base
            .owner
            .get()
            .is_some_and(|o| o.kind == ScopeKind::Class)
        {
            entity_node.get_same_link(|f| &f.base.owner)
        } else if let Some(bef) = entity_node.get_same_link(|f| &f.befriending) {
            bef.get_same_link(|b| &b.entity)
                .and_then(|e| e.get_same_link(|c| &c.scope))
        } else {
            None
        };
        let own_copy = !entity.body.is_null()
            && ((entity.explicit_specialization.get()
                && Self::WithinInstance(copied_owner.map(ArenaNode::as_ref)))
                || (entity.primary.is_null()
                    && Self::SpecializedWithinInstance(copied_owner.map(ArenaNode::as_ref))));
        let mut definition = if own_copy {
            Some(entity_node)
        } else {
            pattern_node(entity_node).or_else(|| entity_node.get_same_link(|f| &f.primary))
        };
        if let Some(def) = definition
            && def.synthesized.get()
            && !def.defaulted.get()
            && def.body.is_null()
            && pattern_view(entity).is_some()
        {
            return self.instantiate_synthesized_definition(entity_node);
        }
        if let Some(def) = definition
            && pattern_view(entity).is_some()
        {
            let mut outer = Some(def);
            while let Some(o) = outer
                && o.body.is_null()
                && !o.synthesized.get()
            {
                outer = crate::compat::cpp_try!(self.outside_pattern_member(o.as_ref()));
            }
            if let Some(o) = outer
                && !o.body.is_null()
            {
                definition = Some(o);
            }
        }
        let mut outside = false;
        if let Some(def) = definition
            && pattern_view(entity).is_none()
            && entity
                .primary
                .get()
                .is_some_and(|p| ptr::eq(def.as_ref(), p))
            && def.body.is_null()
            && let Some(mut outer_cur) = pattern_node(def)
        {
            let mut outer = Some(outer_cur);
            while let Some(o) = outer
                && o.body.is_null()
            {
                outer = crate::compat::cpp_try!(self.outside_pattern_member(o.as_ref()));
            }
            if let Some(o) = outer {
                outer_cur = o;
                definition = Some(outer_cur);
                outside = true;
            }
        }
        let copied = own_copy
            || definition.is_some_and(|def| {
                def.scope.is_null()
                    && (Self::WithinInstance(def.base.owner.get())
                        || (def.instantiated.get()
                            && Self::SpecializedWithinInstance(def.base.owner.get())))
                    && if pattern_view(entity).is_some() {
                        def.template_parameters.is_null()
                    } else {
                        entity
                            .primary
                            .get()
                            .is_some_and(|p| ptr::eq(def.as_ref(), p))
                            && !def.template_parameters.is_null()
                    }
            });
        let Some(definition_node) = definition else {
            return Ok(false);
        };
        let definition = definition_node.as_ref();
        let Some(def_body) = definition.body.borrow() else {
            return Ok(false);
        };
        if !definition.defined.get() || (definition.scope.is_null() && !copied) {
            return Ok(false);
        }
        if entity.primary.get().is_some_and(|p| ptr::eq(definition, p))
            && let Some(def_templ) = definition.templ.get()
            && let Some(declared) = def_templ.definition_type.get()
            && let Some(func_templ) = entity.templ.get()
            && !func_templ
                .definition_type
                .get()
                .is_some_and(|t| ptr::eq(t, declared))
        {
            let head = def_templ.head.get().must();
            let args_slice = if head.parameter_count() == 0 {
                &[]
            } else {
                refs_as_opt_refs(func_templ.argument_list())
            };
            let substitution = Self::substitution_of(head, args_slice);
            let ty = crate::compat::cpp_try!(self.substitute_function(
                declared,
                &substitution,
                !def_templ.trailing_result.get(),
            ));
            if ty.is_none() {
                return Ok(false);
            }
            entity_node
                .get_same_link(|f| &f.templ)
                .must()
                .set_link_ref(|f| &f.definition_type, Some(declared));
        }
        entity.instantiation.set(FactState::InProgress);
        let parent: ArenaNode<'a, Scope>;
        if own_copy {
            parent = copied_owner.must();
        } else if outside {
            parent =
                crate::compat::cpp_try!(self.member_template_frame(entity_node, definition_node));
        } else if pattern_view(entity).is_some() {
            let mut owner_node = entity_node.get_same_link(|f| &f.base.owner).must();
            if owner_node.as_ref().kind != ScopeKind::Class
                && let Some(bef) = entity_node.get_same_link(|f| &f.befriending)
            {
                owner_node = bef
                    .get_same_link(|b| &b.entity)
                    .must()
                    .get_same_link(|c| &c.scope)
                    .must();
            }
            if let Some(tp) = definition_node.get_same_link(|f| &f.template_parameters) {
                parent = crate::compat::cpp_try!(self.outside_frames(
                    Some(tp),
                    &[],
                    owner_node.as_ref().entity.get_as::<ClassEntity>().must(),
                    owner_node,
                    definition.scope.get().and_then(|s| s.parent.get()),
                ));
            } else {
                parent = owner_node;
            }
        } else {
            let after_node = definition_node
                .get_same_link(|f| &f.scope)
                .and_then(|s| s.get_same_link(|s| &s.parent))
                .unwrap_or_else(|| {
                    definition_node
                        .get_same_link(|f| &f.template_parameters)
                        .must()
                });
            let after = after_node.as_ref();
            let arg_count = definition
                .templ
                .get()
                .and_then(|t| t.head.get())
                .map_or(0, |h| h.parameter_count());
            let args_slice = if arg_count == 0 {
                &[]
            } else {
                refs_as_opt_refs(entity.templ.get().must().argument_list())
            };
            let after_parent = after_node.get_same_link(|s| &s.parent).must();
            parent = crate::compat::cpp_try!(
                self.instantiation_frame(
                    definition_node
                        .get_same_link(|f| &f.template_parameters)
                        .must(),
                    args_slice,
                    after_parent,
                    None,
                    None,
                )
            );
            super::super::semantic_graph_h::Scope::set_bridge(
                parent.as_ref(),
                super::super::semantic_graph_h::Scope::bridge(after),
            );
        }
        self.instantiate_function_body(entity_node, entity, definition, def_body, parent)
    }

    fn instantiate_function_body(
        &self,
        entity_node: ArenaNode<'a, FunctionEntity>,
        entity: &'a FunctionEntity,
        definition: &'a FunctionEntity,
        def_body: &'a crate::ast_declarations_h::FunctionBody,
        mut parent: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(parent.as_ref())));
        let packs = expander.get();
        let has_packs = packs.is_some();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let mut source = definition.parameters.ref_node();
        let mut inner: Option<&'a FunctionEntity> = Some(definition);
        while let Some(cur) = inner {
            let outer = if let Some(pat) = pattern_view(cur) {
                Some(pat)
            } else if has_packs {
                crate::compat::cpp_try!(self.outside_pattern_member(cur)).map(ArenaNode::as_ref)
            } else {
                None
            };
            let Some(outer) = outer else {
                break;
            };
            if ptr::eq(outer, cur)
                || outer
                    .body
                    .borrow()
                    .is_none_or(|b| b.body.ptr() != def_body.body.ptr())
            {
                break;
            }
            if let Some(params) = outer.parameters.ref_node() {
                source = Some(params);
            }
            inner = Some(outer);
        }
        let mut parameters = source;
        if has_packs && parameters.is_some() {
            parameters =
                crate::compat::cpp_try!(cloner.parameter_clause(parameters).map_err(|e| {
                    match e.into_kind() {
                        CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                        CloneFailureKind::Expansion(e) => e,
                    }
                }));
            parent = crate::compat::cpp_try!(self.function_pack_scope(
                parent,
                source.must().get(),
                cloner.parameter_packs(),
                entity.base.r#type.get().must(),
            ));
        }
        let body =
            crate::compat::cpp_try!(cloner.body(Some(RefNode::from_ref(def_body))).map_err(|e| {
                match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                }
            }))
            .must();
        let body_location = def_body.body.get().map_or(0, |b| b.base_.location);
        crate::compat::cpp_try!(Self::check_stack(self, body_location));
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            if let Some(templ) = entity.templ.get() {
                templ.depth().wrapping_add(1)
            } else {
                self.instantiation_depth_.get().wrapping_add(1)
            },
            body_location,
        ));
        crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            false,
            Self::definition_context(definition),
            || -> Result<(), AnalyzerFailure> {
                entity.defined.set(true);
                entity.inline_member.set(true);
                entity
                    .definition_location
                    .set(definition.definition_location.get());
                if pattern_view(entity).is_none() && !entity.primary.is_null() {
                    crate::compat::cpp_try!(self.substitute_throw_specification(entity));
                }
                let closure_done = if let Some(owner) = entity.base.owner.get()
                    && owner.kind == ScopeKind::Class
                    && let Some(owner_cls) = owner.entity.get_as::<ClassEntity>()
                    && self
                        .graph_
                        .closure_facts_node(ptr::from_ref(owner_cls))
                        .is_some()
                {
                    crate::compat::cpp_try!(self.instantiate_closure_body(
                        owner_cls,
                        entity_node,
                        parameters,
                        body,
                        parent,
                    ))
                } else {
                    false
                };
                if !closure_done {
                    crate::compat::cpp_try!(self.function_body(
                        entity_node,
                        entity.base.r#type.get().must(),
                        parameters,
                        body,
                        None,
                        Some(parent),
                    ));
                }
                crate::compat::cpp_try!(self.virtual_definition(entity, body_location));
                Ok(())
            },
        ));
        entity.instantiation.set(FactState::Done);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .instantiated_functions
                .set(self.graph_.instantiated_functions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .instantiated_functions
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(true)
    }
}
pub fn HasDefault(head: &TemplateHead, index: u32) -> bool {
    let idx = index as usize;
    !head.default_types()[idx].is_null() || !head.default_values()[idx].is_null()
}
pub fn IsDependentMember(binding: &Binding) -> bool {
    binding
        .entity
        .handle()
        .and_then(|entity| entity.downcast::<TemplateParameterEntity>())
        .is_some_and(|parameter| !parameter.qualifier.is_null())
}
