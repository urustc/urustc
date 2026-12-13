use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn template_id_binding(
        &self,
        found_node: ArenaNode<'a, Binding>,
        component: &'a super::super::ast_names_h::NameComponent,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        use super::super::analyzer_keys_h::SpecializationKey;
        use super::super::entity_records_h::ClassEntity;
        use super::super::semantic_graph_h::BindingKind;
        let Some(name) = crate::compat::cpp_try!(self.template_name_type(found_node, true)) else {
            return Ok(None);
        };
        let parameter = found_node
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<TemplateParameterEntity>);
        let own = parameter
            .filter(|param| param.as_ref().template_template.get() && !WrittenExpansion(component))
            .and_then(|param| param.get_same_link(|p| &p.template_head));
        let templ_node = if name.kind == TypeKind::Template {
            found_node
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<ClassEntity>)
                .filter(|cls| ptr::eq(cls.as_ptr().cast::<Entity>(), name.entity.ptr()))
                .or_else(|| {
                    self.types_
                        .entity_node(name)
                        .and_then(ArenaNode::downcast::<ClassEntity>)
                })
        } else {
            None
        };
        let Some(templ_node) = templ_node else {
            let mut given = TypeList::new();
            if !crate::compat::cpp_try!(
                self.template_arguments(
                    component,
                    scope,
                    &mut given,
                    own.map(ArenaNode::as_ref)
                        .or_else(|| Self::TemplateHeadOf(Some(name))),
                    None,
                )
            ) {
                return Ok(None);
            }
            if let Some(own) = own {
                let declared_in = found_node.get_same_link(|b| &b.declared_in);
                crate::compat::cpp_try!(self.default_template_arguments(
                    own,
                    &mut given,
                    component.location,
                    declared_in,
                ));
            }
            if self.failed() {
                return Ok(None);
            }
            let specialization = crate::compat::cpp_try!(self.specialize_template(
                name,
                &mut given,
                component.location,
            ));
            return Ok(if let Some(specialization) = specialization {
                let templ_entity = found_node
                    .get_same_link(|b| &b.entity)
                    .filter(|e| ptr::eq(e.as_ptr(), name.entity.ptr()))
                    .unwrap_or_else(|| self.types_.entity_node(name).must());
                Some(crate::compat::cpp_try!(
                    self.specialization_binding(specialization, templ_entity)
                ))
            } else {
                None
            });
        };
        let templ = templ_node.as_ref();
        let Some(head_node) = templ_node
            .get_same_link(|c| &c.templ)
            .and_then(|t| t.get_same_link(|t| &t.head))
        else {
            return Ok(None);
        };
        let head = head_node.as_ref();
        let mut arguments = TypeList::new();
        if !crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut arguments,
            Some(head),
            None,
        )) {
            return Ok(None);
        }
        if let Some(own) = own {
            let declared_in = found_node.get_same_link(|b| &b.declared_in);
            crate::compat::cpp_try!(self.default_template_arguments(
                own,
                &mut arguments,
                component.location,
                declared_in,
            ));
        }
        let specialization: Option<ArenaNode<'a, ClassEntity>>;
        if arguments.len() < head.parameter_count() as usize {
            for slot in arguments.as_mut_slice() {
                if let Some(argument) = *slot {
                    *slot = Some(argument.canonical_type());
                }
            }
            let given = SpecializationKey {
                primary: ptr::from_ref(templ).cast(),
                arguments: KeySlice::from_slice(arguments.as_slice()),
            };
            if let Some(found_given) = self.specializations_.find_by(&given) {
                specialization = found_given.downcast::<ClassEntity>();
            } else {
                let stored = crate::compat::cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
                let key = SpecializationKey {
                    primary: ptr::from_ref(templ).cast(),
                    arguments: KeySlice::from_slice(stored),
                };
                crate::compat::cpp_try!(self.default_template_arguments_with_template(
                    head_node,
                    &mut arguments,
                    component.location,
                    None,
                    parameter.is_some(),
                ));
                let spec_node = if self.failed() {
                    None
                } else {
                    crate::compat::cpp_try!(self.class_specialization_node(
                        templ_node,
                        &arguments,
                        component.location,
                        self.soft_substitution_.get() == 0,
                    ))
                };
                if let Some(spec) = spec_node {
                    crate::compat::cpp_try!(self.specializations_.insert(&key, &spec.upcast()));
                }
                specialization = spec_node;
            }
        } else {
            crate::compat::cpp_try!(self.default_template_arguments(
                head_node,
                &mut arguments,
                component.location,
                None,
            ));
            specialization = if self.failed() {
                None
            } else {
                crate::compat::cpp_try!(self.class_specialization_node(
                    templ_node,
                    &arguments,
                    component.location,
                    self.soft_substitution_.get() == 0,
                ))
            };
        }
        let Some(specialization) = specialization else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                component.location,
                super::super::analyzer_h::Message::new(
                    c"template arguments that do not match their template's parameters"
                ),
                false,
            ));
            return Ok(None);
        };
        let spec_templ_node = specialization.get_same_link(|c| &c.templ).must();
        let spec_templ = spec_templ_node.as_ref();
        let partial = if spec_templ.dependent.get() {
            crate::compat::cpp_try!(self.partial_of_arguments(
                templ,
                spec_templ.argument_types().unwrap_or(&[]),
                scope,
                false,
            ))
        } else {
            None
        };
        if let Some(partial) = partial
            && let Some(binding) = partial
                .get_same_link(|c| &c.templ)
                .and_then(|t| t.get_same_link(|t| &t.binding))
            && self.current_instantiation(partial.as_ref(), Some(scope.as_ref()))
        {
            return Ok(Some(binding));
        }
        if !spec_templ.primary_arguments.get()
            || !self.current_instantiation(templ, Some(scope.as_ref()))
        {
            return Ok(spec_templ_node.get_same_link(|t| &t.binding));
        }
        let templ_facts_node = templ_node.get_same_link(|c| &c.templ).must();
        if templ_facts_node.as_ref().binding.is_null() {
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Type,
                templ.base.name.borrow(),
                Some(templ_node.upcast()),
                templ.base.r#type.get(),
            ));
            crate::semantic_graph_h::Binding::set_hidden(binding.as_ref(), true);
            binding.as_ref().key.set(templ.key.get());
            templ_facts_node.set_same_link(|facts| &facts.binding, Some(binding));
        }
        Ok(templ_facts_node.get_same_link(|facts| &facts.binding))
    }
    pub(super) fn try_link_member(
        &self,
        pat_cursor: &mut MemberBindingCursor<'a>,
        inst_cursor: &mut MemberBindingCursor<'a>,
        src: Option<GraphRef<'a, Binding>>,
        dst: Option<GraphRef<'a, Binding>>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::entity_records_h::VariableEntity;
        use super::super::function_records_h::{FunctionEntity, pattern_view};
        let (Some(src), Some(dst)) = (src, dst) else {
            return Ok(());
        };
        let (Some(pat_entity), Some(inst_entity)) =
            (src.get().entity.handle(), dst.get().entity.handle())
        else {
            return Ok(());
        };
        let kind = inst_entity.kind();
        if pat_entity.kind() != kind {
            return Ok(());
        }
        let (pat_templated, inst_templated) = if kind == EntityKind::Function {
            let function = inst_entity.cast::<FunctionEntity>().get();
            if pattern_view(function).is_some() {
                return Ok(());
            }
            let source = pat_entity.cast::<FunctionEntity>().get();
            let templated = function.templated.get();
            if templated {
                if !source.templated.get()
                    || (req(function.base.owner.get()).kind != ScopeKind::Class
                        && (function.befriending.is_null() || source.body.is_null()))
                {
                    return Ok(());
                }
            } else if !function.primary.is_null()
                || (req(function.base.owner.get()).kind != ScopeKind::Class
                    && !function.instantiated.get())
            {
                return Ok(());
            }
            (source.templated.get(), templated)
        } else if kind == EntityKind::Variable {
            let variable = inst_entity.cast::<VariableEntity>().get();
            if variable.member.get() || !variable.templ.is_null() {
                return Ok(());
            }
            (false, false)
        } else {
            return Ok(());
        };
        let pattern_node = pat_cursor.resolve(self, src, pat_templated);
        let instance_node = inst_cursor.resolve(self, dst, inst_templated);
        let pat_ent = req(pattern_node.get_same_link(|b| &b.entity));
        let inst_ent = req(instance_node.get_same_link(|b| &b.entity));
        if kind == EntityKind::Function {
            let function_node = inst_ent.cast::<FunctionEntity>();
            let facts = crate::compat::cpp_try!(self.function_template_facts(function_node));
            facts.set_same_link(|f| &f.pattern, Some(pat_ent.cast::<FunctionEntity>()));
            if !inst_templated {
                function_node.as_ref().instantiated.set(true);
            }
        } else {
            let inst_var = inst_ent.cast::<VariableEntity>();
            let facts = crate::compat::cpp_try!(self.variable_template_facts(inst_var));
            facts.set_same_link(|f| &f.pattern, Some(pat_ent.cast::<VariableEntity>()));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn link_member_patterns(
        &self,
        class_scope: Option<ArenaNode<'a, Scope>>,
        pattern_scope: Option<ArenaNode<'a, Scope>>,
        pattern: RefNode<'a, super::super::ast_declarations_h::ClassSpecifier>,
        instance: RefNode<'a, super::super::ast_declarations_h::ClassSpecifier>,
        first: u32,
        end: u32,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::ast_declarations_h::{
            FunctionDecl, SimpleDecl, SpecialMemberDecl, TemplateDecl,
        };
        use super::super::ast_h::DeclKind;
        let pattern_members = pattern.get().members.as_slice();
        let instance_members = instance.get().members.as_slice();
        let start = first as usize;
        let limit = (end as usize)
            .min(pattern_members.len())
            .min(instance_members.len());
        if start >= limit {
            return Ok(());
        }
        let mut inst_cursor = MemberBindingCursor::new(class_scope);
        let mut pat_cursor = MemberBindingCursor::new(pattern_scope);
        for (from_slot, to_slot) in pattern_members[start..limit]
            .iter()
            .zip(&instance_members[start..limit])
        {
            let (Some(mut from), Some(mut to)) = (from_slot.get(), to_slot.get()) else {
                continue;
            };
            while super::super::ast_declarations_h::IsTemplateDeclaration(from.kind)
                && super::super::ast_declarations_h::IsTemplateDeclaration(to.kind)
            {
                from = req(from.cast::<TemplateDecl>().get().declaration.get());
                to = req(to.cast::<TemplateDecl>().get().declaration.get());
            }
            let (src, dst) = match from.kind {
                DeclKind::Function => (
                    from.cast::<FunctionDecl>().get().declared.handle(),
                    to.cast::<FunctionDecl>().get().declared.handle(),
                ),
                DeclKind::SpecialMember => (
                    from.cast::<SpecialMemberDecl>().get().declared.handle(),
                    to.cast::<SpecialMemberDecl>().get().declared.handle(),
                ),
                DeclKind::Simple | DeclKind::BitField => {
                    let left = from.cast::<SimpleDecl>().get();
                    let right = to.cast::<SimpleDecl>().get();
                    for (l, r) in left.declarators.iter().zip(right.declarators.iter()) {
                        crate::compat::cpp_try!(self.try_link_member(
                            &mut pat_cursor,
                            &mut inst_cursor,
                            l.declared.handle(),
                            r.declared.handle(),
                        ));
                    }
                    continue;
                }
                _ => continue,
            };
            crate::compat::cpp_try!(self.try_link_member(
                &mut pat_cursor,
                &mut inst_cursor,
                src,
                dst,
            ));
        }
        Ok(())
    }
    pub(in super::super) fn link_member(
        &self,
        pattern: ArenaNode<'a, super::super::semantic_graph_h::Binding>,
        instance: ArenaNode<'a, super::super::semantic_graph_h::Binding>,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::entity_records_h::VariableEntity;
        use super::super::function_records_h::{FunctionEntity, pattern_view};
        let (Some(pat_entity), Some(inst_entity)) = (
            pattern.get_same_link(|b| &b.entity),
            instance.get_same_link(|b| &b.entity),
        ) else {
            return Ok(());
        };
        let kind = inst_entity.as_ref().kind();
        if pat_entity.as_ref().kind() != kind {
            return Ok(());
        }
        if kind == EntityKind::Function {
            let function_node = inst_entity.cast::<FunctionEntity>();
            let function = function_node.as_ref();
            if pattern_view(function).is_some() {
                return Ok(());
            }
            let source_node = pat_entity.cast::<FunctionEntity>();
            let source = source_node.as_ref();
            let templated = function.templated.get();
            if templated {
                if !source.templated.get()
                    || (req(function.base.owner.get()).kind != ScopeKind::Class
                        && (function.befriending.is_null() || source.body.is_null()))
                {
                    return Ok(());
                }
            } else if !function.primary.is_null()
                || (req(function.base.owner.get()).kind != ScopeKind::Class
                    && !function.instantiated.get())
            {
                return Ok(());
            }
            let facts = crate::compat::cpp_try!(self.function_template_facts(function_node));
            facts.set_same_link(|f| &f.pattern, Some(source_node));
            if !templated {
                function.instantiated.set(true);
            }
        } else if kind == EntityKind::Variable {
            let variable_node = inst_entity.cast::<VariableEntity>();
            let variable = variable_node.as_ref();
            if variable.member.get() || !variable.templ.is_null() {
                return Ok(());
            }
            let facts = crate::compat::cpp_try!(self.variable_template_facts(variable_node));
            facts.set_same_link(|f| &f.pattern, Some(pat_entity.cast::<VariableEntity>()));
        }
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn substituted_scope(
        &self,
        scope: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        substitution: &super::super::template_records_h::Substitution<'_, 'a>,
        operand: Option<&'a super::super::entity_records_h::TemplateParameterEntity>,
        default_function: Option<&'a FunctionEntity>,
    ) -> Result<ArenaNode<'a, super::super::semantic_graph_h::Scope>, AnalyzerFailure> {
        use super::super::analyzer_keys_h::DefaultKey;
        use super::super::entity_records_h::{Entity, EntityKind};
        use super::super::lookup_h::NameLookup;
        use super::super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
        let scope_ref = scope.as_ref();
        let shared = default_function.is_some() && Scope::default_parameters(scope_ref);
        let key = DefaultKey {
            r#type: ptr::from_ref(scope_ref).cast(),
            scope: default_function.map_or(ptr::null(), ptr::from_ref).cast(),
        };
        if shared && let Some(known) = self.default_argument_frames_.find(&key) {
            return Ok(known);
        }
        if scope_ref.kind == ScopeKind::TemplateParameters {
            let mut binding = scope_ref.bindings.get();
            while let Some(current) = binding {
                if let Some(param) = current.entity.get_as::<TemplateParameterEntity>()
                    && u32::from(param.depth.get()) == substitution.depth
                {
                    return Ok(crate::compat::cpp_try!(self.instantiation_frame(
                        scope,
                        substitution.arguments,
                        scope.get_same_link(|s| &s.parent).must(),
                        None,
                        (!substitution.elements.is_empty()).then_some(substitution.elements),
                    )));
                }
                binding = current.next.get();
            }
        }
        if scope_ref.kind != ScopeKind::Function || !scope_ref.entity.is_null() {
            return Ok(
                crate::compat::cpp_try!(self.enclosing_frame(scope, substitution)).unwrap_or(scope),
            );
        }
        let parent = if let Some(parent_scope) = scope.get_same_link(|s| &s.parent) {
            Some(crate::compat::cpp_try!(self.substituted_scope(
                parent_scope,
                substitution,
                operand,
                default_function,
            )))
        } else {
            None
        };
        let result = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Function,
            parent,
            None,
            None,
            None,
        ));
        Scope::set_dumped(result.as_ref(), false);
        Scope::set_guarded(result.as_ref(), Scope::guarded(scope_ref));
        Scope::set_default_parameters(result.as_ref(), Scope::default_parameters(scope_ref));
        let mut packs: Option<ArenaNode<'a, super::super::semantic_graph_h::Scope>> = None;
        let failure = self.failure_.get();
        let mut binding = scope_ref.bindings.get();
        while let Some(current) = binding {
            let visit = || -> Result<(), AnalyzerFailure> {
                if current.kind != BindingKind::Parameter {
                    return Ok(());
                }
                let cur_type = current.r#type.get();
                let skipped = cur_type.is_none()
                    || match operand {
                        Some(op) => crate::compat::cpp_try!(self.unnamed_parameter(op, current)),
                        None => false,
                    };
                if !skipped
                    && let Some(b_type) = cur_type
                    && b_type.kind == TypeKind::Expansion
                    && let Some(b_name) = current.name.borrow()
                {
                    let mut elements = TypeList::new();
                    crate::compat::cpp_try!(self.substitute_list(
                        &[Some(b_type)],
                        substitution,
                        &mut elements,
                    ));
                    if let Some(pack_elems) = all_some_refs(elements.as_slice())
                        && pack_elems.iter().all(|e| e.kind != TypeKind::Expansion)
                    {
                        for (i, &el) in pack_elems.iter().enumerate() {
                            let name =
                                crate::compat::cpp_try!(self.pack_element_name(b_name, i as u32));
                            let parameter =
                                crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                                    EntityKind::Parameter,
                                    Some(name),
                                    Some(result),
                                    Some(el),
                                ));
                            let declared = crate::compat::cpp_try!(self.new_binding_node(
                                BindingKind::Parameter,
                                Some(name),
                                Some(parameter),
                                Some(el),
                            ));
                            crate::semantic_graph_h::Binding::set_dependent(
                                declared.as_ref(),
                                true,
                            );
                            Self::print_in_node(result, declared);
                            crate::compat::cpp_try!(self.declare_in(result, declared));
                        }
                        let packs_scope = match packs {
                            Some(p) => p,
                            None => {
                                let p = crate::compat::cpp_try!(self.new_scope_node(
                                    ScopeKind::TemplateParameters,
                                    Some(result),
                                    None,
                                    None,
                                    None,
                                ));
                                Scope::set_dumped(p.as_ref(), false);
                                packs = Some(p);
                                p
                            }
                        };
                        let ty = crate::compat::cpp_try!(self.types_.pack(pack_elems));
                        let pack = crate::compat::cpp_try!(self.new_binding_node(
                            BindingKind::TypeAlias,
                            Some(b_name),
                            None,
                            Some(ty),
                        ));
                        crate::semantic_graph_h::Binding::set_hidden(pack.as_ref(), true);
                        Self::print_in_node(packs_scope, pack);
                        crate::compat::cpp_try!(self.declare_in(packs_scope, pack));
                        return Ok(());
                    }
                }
                let ty = if skipped {
                    None
                } else {
                    crate::compat::cpp_try!(self.substitute(cur_type, substitution))
                };
                let b_name = current.name.borrow();
                let parameter = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                    EntityKind::Parameter,
                    b_name,
                    Some(result),
                    ty,
                ));
                let declared = crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::Parameter,
                    b_name,
                    Some(parameter),
                    ty,
                ));
                crate::semantic_graph_h::Binding::set_dependent(
                    declared.as_ref(),
                    cur_type.is_none_or(|t| self.dependent_type(t)),
                );
                Self::print_in_node(result, declared);
                if b_name.is_some() {
                    crate::compat::cpp_try!(self.declare_in(result, declared));
                }
                Ok(())
            };
            let mut visit = visit;
            crate::compat::cpp_try!(visit());
            binding = current.next.get();
            self.failure_.set(failure);
        }
        if Scope::default_parameters(scope_ref) {
            let mut previous = result.get_same_link(|s| &s.parent);
            while let Some(prev) = previous
                && prev.as_ref().kind == ScopeKind::TemplateParameters
            {
                previous = prev.get_same_link(|s| &s.parent);
            }
            let root = if ptr::eq(
                NameLookup::default_parameter_root(self.names_, scope_ref),
                scope_ref,
            ) {
                result
            } else {
                NameLookup::default_parameter_root_node(self.names_, previous.must())
            };
            crate::compat::cpp_try!(NameLookup::index_default_parameters(
                self.names_,
                result,
                root,
            ));
        }
        let completed = packs.unwrap_or(result);
        if shared && !self.failed() {
            crate::compat::cpp_try!(self.default_argument_frames_.insert(&key, &completed));
        }
        Ok(completed)
    }
    pub(super) fn enclosing_frame(
        &self,
        scope: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        substitution: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<ArenaNode<'a, super::super::semantic_graph_h::Scope>>, AnalyzerFailure> {
        use super::super::semantic_graph_h::{BindingKind, ScopeKind};
        let scope_ref = scope.as_ref();
        let mut parameters = Some(scope_ref);
        while let Some(current) = parameters
            && !Self::DeclaresDepth(Some(current), substitution.depth)
        {
            parameters = current.parent.get();
        }
        let Some(parameters) = parameters else {
            return Ok(None);
        };
        let frame = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::TemplateParameters,
            Some(scope),
            None,
            None,
            None,
        ));
        Scope::set_dumped(frame.as_ref(), false);
        frame.as_ref().lists.set(0);
        let mut binding = parameters.bindings.get();
        while let Some(current) = binding {
            if (current.kind == BindingKind::Type || current.kind == BindingKind::TemplateValue)
                && let Some(parameter) = current.entity.get_as::<TemplateParameterEntity>()
            {
                let idx = parameter.index.get() as usize;
                if u32::from(parameter.depth.get()) == substitution.depth
                    && let Some(&arg) = substitution.arguments.get(idx)
                    && let Some(param_name) = parameter.base.name.borrow()
                    && let Some(found) = crate::compat::cpp_try!(self.names_.unqualified(
                        scope_ref,
                        param_name,
                        super::super::lookup_h::LookupFilter::Ordinary,
                    ))
                    .binding
                    .filter(|found| ptr::eq(found.as_ref(), current))
                {
                    crate::compat::cpp_try!(self.bind_argument(
                        frame,
                        found,
                        arg,
                        substitution.elements.get(idx).copied().unwrap_or(-1),
                    ));
                }
            }
            binding = current.next.get();
        }
        Ok(Some(frame))
    }
    #[inline(never)]
    pub(in super::super) fn match_template_arguments(
        &self,
        head: &'a super::super::template_records_h::TemplateHead,
        given: &[Option<&'a Type>],
        out: &mut TypeList<'a>,
        fatal: bool,
        location: u32,
        partial: bool,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::template_records_h::Substitution;
        out.truncate(0);
        let params = head.parameter_list();
        let mut rest = given;
        for &parameter in params {
            if parameter.pack.get() {
                if partial && rest.is_empty() {
                    break;
                }
                let mut elements = super::super::small_list_h::SmallList::<&'a Type, 4>::new();
                let from: &[Option<&'a Type>] = if let Some((Some(first), tail)) =
                    rest.split_first()
                    && first.kind == TypeKind::Pack
                {
                    rest = tail;
                    refs_as_opt_refs(first.param_list())
                } else {
                    let taken = rest;
                    rest = &[];
                    taken
                };
                if parameter.template_template.get() && !parameter.template_head.is_null() {
                    let Some(pack) = crate::compat::cpp_try!(
                        self.matched_template_pack(parameter, from, out, fatal, location,)
                    ) else {
                        return Ok(false);
                    };
                    crate::compat::cpp_try!(out.push(Some(pack)));
                    continue;
                }
                let mut pattern = parameter
                    .value_type
                    .get()
                    .filter(|&ty| self.dependent_type(ty));
                if let Some(p) = pattern
                    && p.kind == TypeKind::Expansion
                {
                    pattern = p.element_type();
                }
                if from.is_empty()
                    && let Some(pat) = pattern
                {
                    use super::super::template_packs_h::kAnyDepth;
                    use super::super::template_records_h::PackList;
                    let mut packs = PackList::new();
                    let mut bound = TypeList::new();
                    crate::compat::cpp_try!(Self::unexpanded_packs(
                        Some(pat),
                        kAnyDepth,
                        &mut packs,
                        Some(&mut bound),
                        true,
                    ));
                    if packs.is_empty()
                        && bound.is_empty()
                        && crate::compat::cpp_try!(self.substitute(
                            Some(pat),
                            &Substitution {
                                depth: u32::from(parameter.depth.get()),
                                arguments: out.as_slice(),
                                elements: &[],
                                bound_element: None,
                            },
                        ))
                        .is_none()
                    {
                        return Ok(false);
                    }
                }
                for (j, &item) in from.iter().enumerate() {
                    let target = if let Some(pat) = pattern {
                        let Some(sub) = crate::compat::cpp_try!(self.substitute(
                            Some(pat),
                            &Substitution {
                                depth: u32::from(parameter.depth.get()),
                                arguments: out.as_slice(),
                                elements: &[],
                                bound_element: Some(j as u32),
                            },
                        )) else {
                            return Ok(false);
                        };
                        Some(sub)
                    } else {
                        None
                    };
                    let Some(element) = crate::compat::cpp_try!(
                        self.matched_element(parameter, item, out, fatal, location, target,)
                    ) else {
                        return Ok(false);
                    };
                    crate::compat::cpp_try!(elements.push(element));
                }
                let pack = crate::compat::cpp_try!(self.types_.pack(elements.as_slice()));
                crate::compat::cpp_try!(out.push(Some(pack)));
                continue;
            }
            let Some((&first, tail)) = rest.split_first() else {
                break;
            };
            if let Some(exp) = first
                && exp.kind == TypeKind::Expansion
            {
                if Self::value_argument(exp.element_type()) != !parameter.value_type.is_null() {
                    if fatal {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"a pack expansion of the wrong kind for its template parameter",
                            ),
                        ));
                    }
                    return Ok(false);
                }
                out.truncate(0);
                for &g in given {
                    crate::compat::cpp_try!(out.push(g.map(Type::canonical_type)));
                }
                return Ok(true);
            }
            rest = tail;
            let Some(argument) = crate::compat::cpp_try!(
                self.matched_element(parameter, first, out, fatal, location, None)
            ) else {
                return Ok(false);
            };
            crate::compat::cpp_try!(out.push(Some(argument)));
        }
        if !rest.is_empty() {
            if rest
                .iter()
                .all(|g| g.is_some_and(|ty| ty.kind == TypeKind::Expansion))
            {
                out.truncate(0);
                for &g in given {
                    crate::compat::cpp_try!(out.push(g.map(Type::canonical_type)));
                }
                return Ok(true);
            }
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"too many template arguments"),
                ));
            }
            return Ok(false);
        }
        Ok(true)
    }
    pub(in super::super) fn matched_element(
        &self,
        parameter: &'a TemplateParameterEntity,
        argument: Option<&'a Type>,
        earlier: &TypeList<'a>,
        fatal: bool,
        location: u32,
        element_type: Option<&'a Type>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(argument) = argument.map(Type::canonical_type) else {
            return Ok(None);
        };
        if parameter.template_template.get() {
            return self.matched_template_element(parameter, Some(argument), fatal, location, None);
        }
        let element = if argument.kind == TypeKind::Expansion {
            argument.element_type()
        } else {
            Some(argument)
        };
        let value = Self::value_argument(element);
        let templ = element.is_some_and(|e| {
            e.kind == TypeKind::Template
                || e.kind == TypeKind::TemplateTemplateParameter
                || (e.kind == TypeKind::BoundPack
                    && e.entity
                        .get_as::<TemplateParameterEntity>()
                        .must()
                        .template_template
                        .get())
        });
        if value != !parameter.value_type.is_null() || templ != parameter.template_template.get() {
            if fatal {
                let message = if templ {
                    c"a template given for a template parameter that is no template template-parameter"
                } else if parameter.template_template.get() {
                    c"a template template-parameter's argument that is no template"
                } else if value {
                    c"a value given for a type template parameter"
                } else {
                    c"a type given for a non-type template parameter"
                };
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
            return Ok(None);
        }
        if argument.kind == TypeKind::Expansion {
            return Ok(Some(argument));
        }
        if argument.kind == TypeKind::Value {
            self.converted_value(
                parameter,
                Some(argument),
                earlier,
                fatal,
                location,
                element_type,
            )
        } else {
            Ok(Some(argument))
        }
    }
    pub(in super::super) fn matched_template_element(
        &self,
        parameter: &'a TemplateParameterEntity,
        argument: Option<&'a Type>,
        fatal: bool,
        location: u32,
        selection: Option<&super::super::template_records_h::Substitution<'_, 'a>>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let Some(argument) = argument.map(Type::canonical_type) else {
            return Ok(None);
        };
        let element = if argument.kind == TypeKind::Expansion {
            argument.element_type()
        } else {
            Some(argument)
        };
        if !element.is_some_and(|e| {
            e.kind == TypeKind::Template
                || e.kind == TypeKind::TemplateTemplateParameter
                || (e.kind == TypeKind::BoundPack
                    && e.entity
                        .get_as::<TemplateParameterEntity>()
                        .must()
                        .template_template
                        .get())
        }) {
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a template template-parameter's argument that is no template",
                    ),
                ));
            }
            return Ok(None);
        }
        if argument.kind == TypeKind::Expansion {
            return Ok(Some(argument));
        }
        if let (Some(own), Some(param_head)) = (
            Self::TemplateHeadOf(Some(argument)),
            parameter.template_head.get(),
        ) && !crate::compat::cpp_try!(self.template_heads_match(
            param_head,
            own,
            selection,
            self.cxx14_.get(),
        )) {
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a template template-argument whose template parameters do not match",
                    ),
                ));
            }
            return Ok(None);
        }
        Ok(Some(argument))
    }
    pub(in super::super) fn deduced_value_placeholder(
        &self,
        target: &'a Type,
        source: &'a Type,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        if self
            .decltype_auto_placeholder_ref()
            .is_some_and(|p| ptr::eq(target, p))
        {
            return Ok(Some(source));
        }
        let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(1, None));
        let pattern = crate::compat::cpp_try!(self.replaced_auto(
            target,
            self.auto_placeholder_ref().must(),
            0,
        ));
        let (ty, category) = if source.is_reference() {
            (
                source.element_type().must(),
                super::super::expression_facts_h::ValueCategory::LValue,
            )
        } else {
            (
                source,
                super::super::expression_facts_h::ValueCategory::PRValue,
            )
        };
        if !crate::compat::cpp_try!(self.deduce_argument(pattern, ty, category, 0, &mut deduced)) {
            return Ok(None);
        }
        Ok(deduced.as_slice().first().copied().flatten())
    }
    #[inline(never)]
    pub(in super::super) fn converted_value(
        &self,
        parameter: &'a TemplateParameterEntity,
        argument: Option<&'a Type>,
        earlier: &TypeList<'a>,
        fatal: bool,
        location: u32,
        element: Option<&'a Type>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::entity_records_h::VariableEntity;
        use super::super::instantiation_context_h::SoftSubstitution;
        use super::super::integral_arithmetic_h::{
            ConvertIntegral, HeldAsWideConstant, IntegralKind, IntegralKindOf, IsIntegralType,
            IsScopedEnumeration, Representable,
        };
        use super::super::semantic_types_h::{ClassTemplateValue, Constant, DeducedClassParameter};
        use super::super::template_addresses_cpp::{AddressArgument, AddressParameterType};
        use super::super::template_records_h::Substitution;
        let Some(mut argument) = argument else {
            return Ok(None);
        };
        let mut target = element.or_else(|| parameter.value_type.get()).must();
        if self.holds_auto(Some(target)) {
            let Some(replacement) = crate::compat::cpp_try!(
                self.deduced_value_placeholder(target, argument.element_type().must(),)
            ) else {
                return Ok(None);
            };
            target = crate::compat::cpp_try!(self.replaced_auto(target, replacement, 0));
        }
        if self.dependent_type(target) {
            let Some(sub) = crate::compat::cpp_try!(self.substitute(
                Some(target),
                &Substitution {
                    depth: u32::from(parameter.depth.get()),
                    arguments: earlier.as_slice(),
                    elements: &[],
                    bound_element: None,
                },
            )) else {
                return Ok(None);
            };
            target = sub;
            if self.dependent_type(target) {
                return Ok(Some(argument));
            }
        }
        target = crate::compat::cpp_try!(self.types_.adjusted_parameter(target));
        if self.cxx20_.get()
            && (ClassTemplateValue(argument)
                || target.unqualified_type().class_entity().is_some()
                || DeducedClassParameter(target))
        {
            let source = argument.element_type().must();
            let cls = source.unqualified_type().class_entity();
            if ClassTemplateValue(argument)
                && (ptr::eq(source, target)
                    || (DeducedClassParameter(target)
                        && cls.and_then(|c| c.templ.get()).is_some_and(|t| {
                            t.pattern
                                .ptr()
                                .cast::<super::super::entity_records_h::Entity>()
                                == target.entity.ptr()
                        })))
            {
                return Ok(Some(argument));
            }
            if AddressArgument(argument)
                && source.is_reference()
                && let Some(var) = argument.entity.get_as::<VariableEntity>()
            {
                let converted = {
                    let soft = SoftSubstitution::new(self);
                    let use_expr = crate::compat::cpp_try!(
                        self.template_argument_object_use(argument, location)
                    );
                    let owner = self.arena_.own_graph(var.base.owner.handle().must());
                    let converted = crate::compat::cpp_try!(self.class_template_argument(
                        use_expr,
                        owner,
                        Some(target),
                    ));
                    if soft.failed() { None } else { converted }
                };
                if converted.is_some() {
                    return Ok(converted);
                }
            }
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a class-valued template argument does not match its parameter",
                    ),
                ));
            }
            return Ok(None);
        }
        if AddressArgument(argument)
            && argument.element_type().is_some_and(Type::is_reference)
            && let Some(var) = argument.entity.get_as::<VariableEntity>()
            && (IsIntegralType(target) || target.kind == TypeKind::Enum)
        {
            let mut value = Constant::zero();
            if var
                .base
                .r#type
                .get()
                .and_then(|ty| ty.unqualified_type().class_entity())
                .is_some()
            {
                let use_expr =
                    crate::compat::cpp_try!(self.template_argument_object_use(argument, location));
                let converted = {
                    let soft = SoftSubstitution::new(self);
                    let owner = self.arena_.own_graph(var.base.owner.handle().must());
                    let converted = crate::compat::cpp_try!(self.template_value(
                        use_expr,
                        owner,
                        Some(target),
                        false,
                    ));
                    if soft.failed() { None } else { converted }
                };
                let Some(converted) = converted else {
                    if fatal {
                        return Err(Self::error(
                            self,
                            location,
                            super::super::analyzer_h::Message::new(
                                c"a class template argument that is not a converted constant expression",
                            ),
                        ));
                    }
                    return Ok(None);
                };
                argument = converted;
            } else if !crate::compat::cpp_try!(self.variable_constant(var, &mut value)) {
                if fatal {
                    return Err(Self::error(
                        self,
                        location,
                        super::super::analyzer_h::Message::new(
                            c"a template argument that is not a constant expression",
                        ),
                    ));
                }
                return Ok(None);
            } else {
                argument = crate::compat::cpp_try!(
                    self.types_
                        .value(value.r#type.must().unqualified_type(), value.bits,)
                );
            }
        }
        if AddressParameterType(target) || AddressArgument(argument) {
            if IsIntegralType(target)
                || target.kind == TypeKind::Enum
                || AddressParameterType(target)
            {
                return self.converted_address(target, argument, fatal, location);
            }
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(
                        c"a non-type template parameter of a type 14.1p4 does not allow",
                    ),
                ));
            }
            return Ok(None);
        }
        let source = argument.element_type().must();
        let mut kind = IntegralKind::new(0, false, false, false);
        let failure = if target.kind == TypeKind::Enum && !ptr::eq(source, target) {
            Some(c"a template argument does not convert to the parameter's enumeration type")
        } else if IsScopedEnumeration(source) && !ptr::eq(source, target) {
            Some(c"a scoped enumeration template argument does not convert to an integer")
        } else if !IntegralKindOf(target, &mut kind) {
            Some(c"a non-type template parameter of incomplete enumeration type")
        } else if !Representable(
            &Constant {
                bits: argument.bound,
                r#type: Some(source),
            },
            kind,
        ) {
            Some(c"a narrowing conversion of a template argument")
        } else if !HeldAsWideConstant(
            &Constant {
                bits: argument.bound,
                r#type: Some(source),
            },
            kind,
        ) {
            Some(c"a 128-bit template argument beyond the 64-bit constants evaluated")
        } else {
            None
        };
        if let Some(message) = failure {
            if fatal {
                return Err(Self::error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(message),
                ));
            }
            return Ok(None);
        }
        Ok(Some(crate::compat::cpp_try!(
            self.types_
                .value(target, ConvertIntegral(argument.bound, kind))
        )))
    }
    #[inline(never)]
    pub(in super::super) fn template_arguments(
        &self,
        component: &'a super::super::ast_names_h::NameComponent,
        scope: ArenaNode<'a, Scope>,
        out: &mut TypeList<'a>,
        head: Option<&'a super::super::template_records_h::TemplateHead>,
        leading_type: Option<&'a Type>,
    ) -> Result<bool, AnalyzerFailure> {
        use super::super::ast_types_h::PackPosition;
        out.truncate(0);
        if let Some(leading_type) = leading_type {
            crate::compat::cpp_try!(out.push(Some(leading_type)));
        }
        let (params, trailing_pack) = match head {
            Some(head) => {
                let params = head.parameter_list();
                (params, params.last().copied().filter(|p| p.pack.get()))
            }
            None => (&[][..], None),
        };
        for argument in component.arguments.iter() {
            let index = out.len();
            let (parameter, target, unknown) = if let Some(&param) = params.get(index) {
                if let Some(value_type) = param.value_type.get() {
                    let target = if !param.pack.get() {
                        crate::compat::cpp_try!(self.argument_target(
                            req(head),
                            index as u32,
                            out.as_slice(),
                        ))
                    } else if !self.dependent_type(value_type) {
                        Some(value_type)
                    } else {
                        None
                    };
                    (Some(param), target, target.is_none())
                } else {
                    (Some(param), None, false)
                }
            } else if let Some(param) = trailing_pack {
                if let Some(value_type) = param.value_type.get() {
                    let target = if !self.dependent_type(value_type) {
                        Some(value_type)
                    } else {
                        None
                    };
                    (Some(param), target, target.is_none())
                } else {
                    (Some(param), None, false)
                }
            } else {
                (None, None, true)
            };
            let is_template_param = parameter.is_some_and(|p| p.template_template.get());
            if parameter.is_none() || is_template_param {
                let mut expansion = false;
                let templ = if let Some(name) = Self::PlainTemplateName(argument, &mut expansion) {
                    crate::compat::cpp_try!(self.template_name_argument(
                        name.get(),
                        scope,
                        parameter.is_some(),
                    ))
                } else {
                    None
                };
                if self.failed() {
                    return Ok(false);
                }
                if let Some(templ) = templ {
                    if expansion {
                        let ty = crate::compat::cpp_try!(
                            self.pack_expansion_type(Some(templ), component.location)
                        );
                        crate::compat::cpp_try!(out.push(ty));
                    } else {
                        crate::compat::cpp_try!(out.push(Some(templ)));
                    }
                    continue;
                }
                if is_template_param && !expansion {
                    return Self::substitution_error(
                        self,
                        component.location,
                        super::super::analyzer_h::Message::new(
                            c"a template template-argument that names no template",
                        ),
                        false,
                    );
                }
            } else if self.failed() {
                return Ok(false);
            }
            if argument.pack {
                crate::compat::cpp_try!(self.expanded_argument(
                    argument,
                    scope,
                    component.location,
                    out,
                ));
                if self.failed() {
                    return Ok(false);
                }
            } else {
                let Some(ty) = crate::compat::cpp_try!(self.template_argument(
                    argument,
                    scope,
                    component.location,
                    target,
                    unknown,
                )) else {
                    return Ok(false);
                };
                if (ty.kind == TypeKind::Pack || ty.kind == TypeKind::Expansion)
                    && argument
                        .r#type
                        .get()
                        .and_then(|t| t.get().declarator.get())
                        .is_some_and(|d| d.pack.get() != PackPosition::None)
                {
                    if ty.kind == TypeKind::Pack {
                        crate::compat::cpp_try!(Self::flattened_arguments(&[Some(ty)], out));
                    } else {
                        crate::compat::cpp_try!(self.bound_expansion(ty, out));
                    }
                } else {
                    crate::compat::cpp_try!(out.push(Some(ty)));
                }
            }
        }
        Ok(true)
    }
    pub(in super::super) fn argument_target(
        &self,
        head: &'a super::super::template_records_h::TemplateHead,
        index: u32,
        earlier: &[Option<&'a Type>],
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let params = head.parameter_list();
        let idx = index as usize;
        let parameter = params[idx];
        let Some(ty) = parameter.value_type.get() else {
            return Ok(None);
        };
        if self.holds_auto(Some(ty)) || !self.dependent_type(ty) {
            return Ok(Some(ty));
        }
        for (&p, &a) in params[..idx].iter().zip(&earlier[..idx]) {
            if p.pack.get() || a.is_some_and(|t| t.kind == TypeKind::Expansion) {
                return Ok(None);
            }
        }
        let Some(ty) = crate::compat::cpp_try!(self.substitute(
            Some(ty),
            &super::super::template_records_h::Substitution {
                depth: u32::from(parameter.depth.get()),
                arguments: &earlier[..idx],
                elements: &[],
                bound_element: None,
            },
        )) else {
            return Ok(None);
        };
        Ok(Some(crate::compat::cpp_try!(
            self.types_.adjusted_parameter(ty)
        )))
    }
    #[inline(never)]
    pub(in super::super) fn template_default(
        &self,
        head_node: ArenaNode<'a, super::super::template_records_h::TemplateHead>,
        (arguments, index): (&[Option<&'a Type>], u32),
        arguments_dependent: bool,
        substitution: bool,
        named_in: Option<ArenaNode<'a, Scope>>,
        substituted_template: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::analyzer_keys_h::DefaultKey;
        use super::super::instantiation_context_h::InstantiationContext;
        use super::super::template_records_h::Substitution;
        let head = head_node.as_ref();
        if let Some(origins) = head_node.get_same_link(|h| &h.deduction_origins) {
            let outer = origins.get_same_link(|o| &o.outer).must();
            let inner = origins.get_same_link(|o| &o.inner).must();
            let outer_count = outer.as_ref().parameter_count();
            if index < outer_count {
                return self.template_default(
                    outer,
                    (arguments, index),
                    arguments_dependent,
                    substitution,
                    named_in,
                    false,
                );
            }
            let inner_index = index.wrapping_sub(outer_count);
            let context = named_in.unwrap_or_else(|| {
                inner
                    .parallel_c(|h| &h.parameters)
                    .must()
                    .node_at(inner_index as usize)
                    .get_same_link(|l| l)
                    .must()
                    .get_same_link(|s| &s.parent)
                    .must()
            });
            let outer_slice = &arguments[..outer_count as usize];
            let context = crate::compat::cpp_try!(self.substituted_scope(
                context,
                &Self::substitution_of(outer.as_ref(), outer_slice),
                None,
                None,
            ));
            return self.with_deduction_default_context(
                origins.as_ref().owner.get().must(),
                arguments,
                context.as_ref(),
                || {
                    let result = crate::compat::cpp_try!(self.template_default(
                        inner,
                        (&arguments[outer_count as usize..], inner_index),
                        arguments_dependent,
                        substitution,
                        Some(context),
                        false,
                    ));
                    if result.is_none() {
                        Ok(None)
                    } else {
                        self.substitute(result, &Self::substitution_of(outer.as_ref(), outer_slice))
                    }
                },
            );
        }
        let idx = index as usize;
        let parameters_node = head_node
            .parallel_c(|h| &h.parameters)
            .must()
            .node_at(idx)
            .get_same_link(|l| l)
            .must();
        let parameters = parameters_node.as_ref();
        let added = self.added_default_ordinal(head, index);
        let ordinal = if added != 0 { added } else { head.ordinal() };
        let ty = head.default_types()[idx].get();
        if added > self.names_.limit() && !substituted_template {
            let loc = if let Some(t) = ty {
                t.location
            } else {
                head.default_values()[idx].get().must().location
            };
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                loc,
                super::super::analyzer_h::Message::new(
                    c"a default template argument declared after the template's context"
                ),
                false,
            ));
            return Ok(None);
        }
        let arg_slice = &arguments[..idx];
        if head.parameter_list()[idx].template_template.get() {
            let frame = crate::compat::cpp_try!(self.instantiation_frame(
                parameters_node,
                arg_slice,
                named_in.unwrap_or_else(|| { parameters_node.get_same_link(|s| &s.parent).must() }),
                None,
                None,
            ));
            let mut expansion = false;
            let name = ty.and_then(|ty| Self::PlainTemplateTypeName(ty, &mut expansion));
            let templ = if let Some(name) = name {
                let depth = crate::compat::cpp_try!(Self::enter_instantiation(
                    self,
                    self.instantiation_depth_.get().wrapping_add(1),
                    name.location,
                ));
                crate::compat::cpp_try!(InstantiationContext::with(
                    self,
                    depth,
                    substitution,
                    ordinal,
                    || self.template_name_argument(name.get(), frame, true),
                ))
            } else {
                None
            };
            let Some(templ) = templ else {
                return Err(Self::error(
                    self,
                    ty.must().location,
                    super::super::analyzer_h::Message::new(
                        c"a template template-parameter's default names no template",
                    ),
                ));
            };
            return Ok(Some(templ));
        }
        let analyzed = if let Some(ty) = ty {
            self.unbound_defaults_.find(&DefaultKey {
                r#type: ptr::from_ref(ty).cast(),
                scope: ptr::from_ref(parameters).cast(),
            })
        } else {
            None
        };
        if let Some(analyzed) = analyzed
            && !self.dependent_type(analyzed)
        {
            return Ok(Some(analyzed));
        }
        let mut dependent =
            self.template_depth_.get() != 0 && (named_in.is_some() || arguments_dependent);
        let mut s = parameters.parent.get();
        while self.template_depth_.get() != 0
            && !dependent
            && let Some(current) = s
            && current.kind != ScopeKind::Namespace
        {
            dependent = Self::templated_class(Some(current));
            s = current.parent.get();
        }
        let value = head.default_values()[idx].node();
        let target = if value.is_some() {
            crate::compat::cpp_try!(self.argument_target(head, index, arguments))
        } else {
            None
        };
        if let Some(analyzed) = analyzed
            && named_in.is_none()
        {
            let depth = Self::default_argument_depth(head, parameters);
            let bound = Substitution {
                depth,
                arguments: arg_slice,
                elements: &[],
                bound_element: None,
            };
            if dependent {
                return self.substitute(Some(analyzed), &bound);
            }
            let depth = crate::compat::cpp_try!(Self::enter_instantiation(
                self,
                self.instantiation_depth_.get().wrapping_add(1),
                ty.must().location,
            ));
            return InstantiationContext::with(self, depth, substitution, ordinal, || {
                self.substitute(Some(analyzed), &bound)
            });
        }
        if dependent && named_in.is_none() {
            let result = if let Some(ty) = ty {
                crate::compat::cpp_try!(self.type_id(ty, parameters_node))
            } else {
                crate::compat::cpp_try!(self.template_value(
                    value.must(),
                    parameters_node,
                    target,
                    false,
                ))
            };
            if result.is_none() || index == 0 {
                return Ok(result);
            }
            let depth = Self::default_argument_depth(head, parameters);
            return self.substitute(
                result,
                &Substitution {
                    depth,
                    arguments: arg_slice,
                    elements: &[],
                    bound_element: None,
                },
            );
        }
        let frame = crate::compat::cpp_try!(self.instantiation_frame(
            parameters_node,
            arg_slice,
            named_in.unwrap_or_else(|| { parameters_node.get_same_link(|s| &s.parent).must() }),
            None,
            None,
        ));
        self.instantiate_template_default(
            frame,
            ty,
            value,
            target,
            dependent,
            (substitution, ordinal),
        )
    }

    fn instantiate_template_default(
        &self,
        frame: ArenaNode<'a, Scope>,
        ty: Option<&'a super::super::ast_types_h::TypeId>,
        value: Option<Node<'a, super::super::ast_expressions_h::Expr>>,
        target: Option<&'a Type>,
        dependent: bool,
        (substitution, ordinal): (bool, u32),
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::ast_clone_h::SyntaxCloner;
        use super::super::instantiation_context_h::InstantiationContext;
        use super::super::template_packs_h::FrameExpander;

        if dependent {
            return if let Some(ty) = ty {
                self.type_id(ty, frame)
            } else {
                self.template_value(value.must(), frame, target, false)
            };
        }
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            if let Some(ty) = ty {
                ty.location
            } else {
                value.must().location
            },
        ));
        InstantiationContext::with(self, depth, substitution, ordinal, || {
            let mut expander =
                crate::compat::cpp_try!(FrameExpander::new(self, Some(frame.as_ref())));
            let packs = expander.get();
            let expands = packs.is_some();
            let mut cloner =
                SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
            if let Some(ty) = ty {
                let ty_ptr = ptr::from_ref(ty);
                let fact_free = !expands
                    && self.fact_free_defaults_.find(ty_ptr.cast()) != PointerMap::kMissing;
                let copy = if fact_free {
                    ty
                } else {
                    crate::compat::cpp_try!(cloner.type_id(Some(RefNode::from_ref(ty))).map_err(
                        |e| match e.into_kind() {
                            super::super::ast_clone_h::CloneFailureKind::Allocation(e) =>
                                AnalyzerFailure::from(e),
                            super::super::ast_clone_h::CloneFailureKind::Expansion(e) => e,
                        }
                    ))
                    .must()
                    .get()
                };
                if !expands && !fact_free && ptr::eq(copy, ty) {
                    crate::compat::cpp_try!(self.fact_free_defaults_.set(ty_ptr.cast(), 1));
                }
                return if self.failed() {
                    Ok(None)
                } else {
                    self.type_id(copy, frame)
                };
            }
            let copy =
                crate::compat::cpp_try!(cloner.expr(value).map_err(|e| match e.into_kind() {
                    super::super::ast_clone_h::CloneFailureKind::Allocation(e) =>
                        AnalyzerFailure::from(e),
                    super::super::ast_clone_h::CloneFailureKind::Expansion(e) => e,
                }));
            if self.failed() {
                Ok(None)
            } else {
                match copy {
                    Some(copy) => self.template_value(copy, frame, target, false),
                    None => Ok(None),
                }
            }
        })
    }

    fn default_argument_depth(head: &TemplateHead, parameters: &Scope) -> u32 {
        let mut depth = u32::from(head.parameter_list()[0].depth.get());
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

        depth
    }

    pub(in super::super) fn default_template_arguments(
        &self,
        head: ArenaNode<'a, super::super::template_records_h::TemplateHead>,
        arguments: &mut TypeList<'a>,
        location: u32,
        named_in: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), AnalyzerFailure> {
        self.default_template_arguments_with_template(head, arguments, location, named_in, false)
    }
    #[inline(never)]
    pub(in super::super) fn default_template_arguments_with_template(
        &self,
        head_node: ArenaNode<'a, super::super::template_records_h::TemplateHead>,
        arguments: &mut TypeList<'a>,
        location: u32,
        named_in: Option<ArenaNode<'a, Scope>>,
        substituted_template: bool,
    ) -> Result<(), AnalyzerFailure> {
        use super::super::template_records_h::HasDefault;
        let head = head_node.as_ref();
        let params = head.parameter_list();
        let mut arguments_dependent = false;
        let track_dependence = self.template_depth_.get() != 0
            && arguments.len() < params.len()
            && !params[arguments.len()].pack.get();
        for &argument in arguments.as_slice() {
            if let Some(argument) = argument {
                if argument.kind == TypeKind::Expansion {
                    return Ok(());
                }
                if track_dependence {
                    arguments_dependent = arguments_dependent || self.dependent_type(argument);
                }
            }
        }
        if arguments.len() > params.len() && head.trailing_pack.get() == head.parameter_count() {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"too many template arguments"),
                false,
            ));
            return Ok(());
        }
        for (i, &param) in params.iter().enumerate().skip(arguments.len()) {
            if param.pack.get() {
                break;
            }
            if !HasDefault(head, i as u32) {
                crate::compat::cpp_try!(Self::substitution_error(
                    self,
                    location,
                    super::super::analyzer_h::Message::new(c"too few template arguments"),
                    false,
                ));
                return Ok(());
            }
            let Some(argument) = crate::compat::cpp_try!(self.template_default(
                head_node,
                (arguments.as_slice(), i as u32),
                arguments_dependent,
                self.soft_substitution_.get() != 0,
                named_in,
                substituted_template,
            )) else {
                return Ok(());
            };
            crate::compat::cpp_try!(arguments.push(Some(argument)));
            if track_dependence {
                arguments_dependent = arguments_dependent || self.dependent_type(argument);
            }
        }
        Ok(())
    }
    #[inline(always)]
    pub(in super::super) fn class_specialization_ref(
        &self,
        templ: &'a super::super::entity_records_h::ClassEntity,
        arguments: &TypeList<'a>,
        location: u32,
        fatal: bool,
    ) -> Result<Option<ArenaNode<'a, super::super::entity_records_h::ClassEntity>>, AnalyzerFailure>
    {
        self.class_specialization(templ, None, arguments, location, fatal)
    }
    #[inline(always)]
    pub(in super::super) fn class_specialization_node(
        &self,
        templ: ArenaNode<'a, super::super::entity_records_h::ClassEntity>,
        arguments: &TypeList<'a>,
        location: u32,
        fatal: bool,
    ) -> Result<Option<ArenaNode<'a, super::super::entity_records_h::ClassEntity>>, AnalyzerFailure>
    {
        self.class_specialization(templ.as_ref(), Some(templ), arguments, location, fatal)
    }
}
