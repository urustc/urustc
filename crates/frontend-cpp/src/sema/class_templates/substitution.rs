use super::*;
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn instantiation_frame(
        &self,
        parameters: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        arguments: &[Option<&'a super::super::semantic_types_h::Type>],
        parent: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        bridge: Option<&'a super::super::semantic_graph_h::Scope>,
        elements: Option<&[i32]>,
    ) -> Result<
        ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        super::super::analyzer_h::AnalyzerFailure,
    > {
        use super::super::analyzer_h::AnalyzerFailure;
        let count = arguments.len();
        let frame = crate::compat::cpp_try!(
            self.new_scope_node(
                ScopeKind::TemplateParameters,
                Some(parent),
                None,
                None,
                None
            )
            .map_err(AnalyzerFailure::Allocation)
        );
        Scope::set_dumped(frame.as_ref(), false);
        frame.as_ref().lists.set(0);
        let mut cursor = parameters.get_same_link(|s| &s.bindings);
        while let Some(binding_node) = cursor {
            let binding = binding_node.as_ref();
            if let Some(parameter) = binding.entity.get_as::<TemplateParameterEntity>() {
                let idx = usize::from(parameter.index.get());
                if idx < count
                    && let Some(param_name) = parameter.base.name.borrow()
                {
                    let bridged = bridge.and_then(|bridge| self.names_.find(bridge, param_name));
                    if bridge.is_none()
                        || bridged.is_some_and(|bridged| {
                            bridged.r#type.is_some_and(|b| ptr::eq(b.as_ref(), binding))
                                || bridged.value.is_some_and(|b| ptr::eq(b.as_ref(), binding))
                        })
                    {
                        crate::compat::cpp_try!(self.bind_argument(
                            frame,
                            binding_node,
                            arguments[idx],
                            elements.map_or(-1, |elements| elements[idx]),
                        ));
                    }
                }
            }
            cursor = binding_node.get_same_link(|b| &b.next);
        }
        Ok(frame)
    }
    pub(in super::super) fn bind_argument(
        &self,
        frame: ArenaNode<'a, super::super::semantic_graph_h::Scope>,
        binding: ArenaNode<'a, super::super::semantic_graph_h::Binding>,
        argument: Option<&'a super::super::semantic_types_h::Type>,
        element: i32,
    ) -> Result<(), super::super::analyzer_h::AnalyzerFailure> {
        use super::super::analyzer_h::AnalyzerFailure;
        use super::super::semantic_graph_h::BindingKind;
        let parameter_node = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<TemplateParameterEntity>();
        let parameter = parameter_node.as_ref();
        if parameter.pack.get() && argument.is_some_and(|arg| arg.kind == TypeKind::Pack) {
            crate::compat::cpp_try!(self.bind_pack(frame, parameter_node, argument, element));
            return Ok(());
        }
        let alias = crate::compat::cpp_try!(
            if !parameter.value_type.is_null() {
                if let Some(argument) = argument {
                    self.value_binding(parameter_node, argument, frame, None)
                } else {
                    self.new_binding_node(
                        BindingKind::TemplateValue,
                        parameter.base.name.borrow(),
                        Some(parameter_node.upcast()),
                        parameter.value_type.get(),
                    )
                }
            } else {
                self.new_binding_node(
                    BindingKind::TypeAlias,
                    parameter.base.name.borrow(),
                    Some(parameter_node.upcast()),
                    argument,
                )
            }
            .map_err(AnalyzerFailure::Allocation)
        );
        Binding::set_hidden(alias.as_ref(), true);
        crate::compat::cpp_try!(self.declare_in(frame, alias));
        Ok(())
    }
}
pub(in super::super) fn DeclaratorName<'d>(
    mut declarator: Option<&'d super::super::ast_types_h::Declarator>,
) -> Option<RefNode<'d, super::super::ast_names_h::Name>> {
    while let Some(current) = declarator {
        if let Some(name) = current.name.get() {
            return Some(name);
        }
        declarator = current.nested.get().map(RefNode::get);
    }
    None
}
pub(in super::super) fn NameDeclared<'d>(
    decl: Option<Node<'d, super::super::ast_declarations_h::Decl>>,
) -> Option<RefNode<'d, super::super::ast_names_h::Name>> {
    use super::super::ast_declarations_h::{
        ClassDecl, DeclKind, EnumDecl, FunctionDecl, SimpleDecl, SpecialMemberDecl, TemplateDecl,
    };
    use super::super::ast_types_h::DeclSpecKind;
    let decl = decl?;
    match decl.kind {
        DeclKind::Function => DeclaratorName(
            decl.cast::<FunctionDecl>()
                .get()
                .declarator
                .get()
                .map(RefNode::get),
        ),
        DeclKind::SpecialMember => decl.cast::<SpecialMemberDecl>().get().name.get(),
        DeclKind::Simple => {
            let simple = decl.cast::<SimpleDecl>().get();
            if let Some(first) = simple.declarators.as_slice().first() {
                return DeclaratorName(first.declarator.get().map(RefNode::get));
            }
            for specifier in simple.specifiers.as_slice() {
                if specifier.kind == DeclSpecKind::Class {
                    return specifier.class_specifier().and_then(|c| c.get().name.get());
                }
            }
            None
        }
        DeclKind::Class => {
            let specifier = &decl.cast::<ClassDecl>().get().specifier;
            if specifier.kind == DeclSpecKind::Class {
                specifier.class_specifier().and_then(|c| c.get().name.get())
            } else {
                specifier.name()
            }
        }
        DeclKind::Enum => decl
            .cast::<EnumDecl>()
            .get()
            .enum_specifier
            .get()
            .and_then(|e| e.get().name.get()),
        DeclKind::Template | DeclKind::ConstrainedTemplate => {
            NameDeclared(decl.cast::<TemplateDecl>().get().declaration.get())
        }
        _ => None,
    }
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn original_member_template(
        &self,
        copy: &'a ClassEntity,
    ) -> Result<Option<&'a ClassEntity>, BadAlloc> {
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        if let Some(pattern) = crate::compat::cpp_try!(self.pattern_member_template(copy)) {
            return Ok(Some(pattern));
        }
        let Some(owner) = copy
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
        else {
            return Ok(None);
        };
        let Some(enclosing) = owner.entity.get_as::<ClassEntity>() else {
            return Ok(None);
        };
        if enclosing
            .templ
            .get()
            .is_none_or(|templ| templ.role.get() != TemplateRole::Template)
        {
            return Ok(None);
        }
        let Some(outer) = crate::compat::cpp_try!(self.original_member_template(enclosing)) else {
            return Ok(None);
        };
        let Some(outer_scope) = outer.scope.get() else {
            return Ok(None);
        };
        let found = crate::compat::cpp_try!(self.names_.own(
            outer_scope,
            copy.base.name.borrow().must(),
            LookupFilter::Elaborated,
        ));
        let pattern = found
            .binding
            .filter(|binding| binding.kind == BindingKind::Type)
            .and_then(|binding| Self::class_template_of(binding.as_ref().entity.handle()));
        Ok(pattern.filter(|&pattern| {
            !ptr::eq(pattern, copy)
                && pattern
                    .templ
                    .get()
                    .is_some_and(|templ| templ.role.get() == TemplateRole::Template)
        }))
    }
    pub(in super::super) fn outside_member_class(
        &self,
        member: &'a ClassEntity,
    ) -> Result<Option<&'a ClassEntity>, BadAlloc> {
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        let Some(owner) = member
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
        else {
            return Ok(None);
        };
        let Some(enclosing) = owner.entity.get_as::<ClassEntity>() else {
            return Ok(None);
        };
        if enclosing
            .templ
            .get()
            .is_none_or(|templ| templ.role.get() != TemplateRole::Template)
        {
            return Ok(None);
        }
        let Some(original) = crate::compat::cpp_try!(self.original_member_template(enclosing))
        else {
            return Ok(None);
        };
        let Some(original_scope) = original.scope.get() else {
            return Ok(None);
        };
        let found = crate::compat::cpp_try!(self.names_.own(
            original_scope,
            member.base.name.borrow().must(),
            LookupFilter::Elaborated,
        ));
        let Some(binding) = found.binding else {
            return Ok(None);
        };
        if binding.kind != BindingKind::Type {
            return Ok(None);
        }
        let Some(pattern) = binding.as_ref().entity.get_as::<ClassEntity>() else {
            return Ok(None);
        };
        if ptr::eq(pattern, member) {
            return Ok(None);
        }
        Ok(
            if pattern.templ.get().is_some_and(|templ| {
                templ.role.get() == TemplateRole::Pattern && !templ.definition.is_null()
            }) && !pattern.scope.is_null()
            {
                Some(pattern)
            } else {
                None
            },
        )
    }
    pub(in super::super) fn outside_pattern_member(
        &self,
        member: &'a FunctionEntity,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, BadAlloc> {
        use super::super::ast_declarations_h::{
            DeclKind, FunctionDecl, SimpleDecl, SpecialMemberDecl, TemplateDecl,
        };
        let Some(owner) = member
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
        else {
            return Ok(None);
        };
        let Some(copy) = owner.entity.get_as::<ClassEntity>() else {
            return Ok(None);
        };
        let copy_key = ptr::from_ref(copy).cast();
        if copy.complete.get()
            && self.outside_paired_classes_.find(copy_key) != PointerMap::kMissing
        {
            let found = self
                .outside_member_index_
                .find(ptr::from_ref(member).cast());
            return Ok(if found != PointerMap::kMissing {
                Some(self.outside_members_.at(found as usize))
            } else {
                None
            });
        }
        let pair_all = copy.complete.get();
        if pair_all {
            crate::compat::cpp_try!(self.outside_paired_classes_.set(copy_key, 1));
        }
        let pattern = if copy
            .templ
            .get()
            .is_some_and(|templ| !templ.definition.is_null())
        {
            crate::compat::cpp_try!(self.original_member_template(copy))
        } else {
            None
        };
        let Some(pattern) = pattern else {
            return Ok(None);
        };
        let Some(to) = pattern.templ.get().must().definition.get() else {
            return Ok(None);
        };
        let mut pat_cursor = MemberBindingCursor::new(
            self.types_
                .class_node(pattern.base.r#type.get().must())
                .and_then(|c| c.get_same_link(|c| &c.scope)),
        );
        let mut result: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut pair = |x: Option<&'a Binding>,
                        y: Option<GraphRef<'a, Binding>>,
                        result: &mut Option<ArenaNode<'a, FunctionEntity>>|
         -> Result<(), BadAlloc> {
            let (Some(x), Some(y)) = (x, y) else {
                return Ok(());
            };
            let Some(source) = x.entity.get_as::<FunctionEntity>() else {
                return Ok(());
            };
            let Some(target) = y.get().entity.get_as::<FunctionEntity>() else {
                return Ok(());
            };
            let matches = ptr::eq(source, member);
            if !matches && !pair_all {
                return Ok(());
            }
            let target_node = pat_cursor
                .resolve(self, y, target.templated.get())
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            if matches {
                *result = Some(target_node);
            }
            if pair_all {
                crate::compat::cpp_try!(self.outside_member_index_.set(
                    ptr::from_ref(source).cast(),
                    self.outside_members_.len() as u32
                ));
                crate::compat::cpp_try!(self.outside_members_.push(target_node));
            }
            Ok(())
        };
        let from = copy.templ.get().must().definition.get().must();
        for (a_slot, b_slot) in from.members.as_slice().iter().zip(to.members.as_slice()) {
            if !pair_all && result.is_some() {
                break;
            }
            let mut a = a_slot.get().must();
            let mut b = b_slot.get().must();
            while super::super::ast_declarations_h::IsTemplateDeclaration(a.kind)
                && super::super::ast_declarations_h::IsTemplateDeclaration(b.kind)
            {
                a = a.cast::<TemplateDecl>().get().declaration.get().must();
                b = b.cast::<TemplateDecl>().get().declaration.get().must();
            }
            if a.kind == b.kind {
                match a.kind {
                    DeclKind::Function => crate::compat::cpp_try!(pair(
                        a.cast::<FunctionDecl>().get().declared.get(),
                        b.cast::<FunctionDecl>().get().declared.handle(),
                        &mut result,
                    )),
                    DeclKind::SpecialMember => crate::compat::cpp_try!(pair(
                        a.cast::<SpecialMemberDecl>().get().declared.get(),
                        b.cast::<SpecialMemberDecl>().get().declared.handle(),
                        &mut result,
                    )),
                    DeclKind::Simple | DeclKind::BitField => {
                        let first = a.cast::<SimpleDecl>().get();
                        let second = b.cast::<SimpleDecl>().get();
                        for (fd, sd) in first
                            .declarators
                            .as_slice()
                            .iter()
                            .zip(second.declarators.as_slice())
                        {
                            crate::compat::cpp_try!(pair(
                                fd.declared.get(),
                                sd.declared.handle(),
                                &mut result,
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(result)
    }
    #[inline(never)]
    pub(in super::super) fn outside_pattern_variable(
        &self,
        member: &'a VariableEntity,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, BadAlloc> {
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        let Some(owner) = member
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
        else {
            return Ok(None);
        };
        let Some(copy) = owner.entity.get_as::<ClassEntity>() else {
            return Ok(None);
        };
        let mut pattern: Option<&'a ClassEntity> = None;
        if Self::instance_class(Some(owner)) {
            let templ = copy.templ.get().must();
            pattern = templ.partial.get().or_else(|| templ.pattern.get());
        } else if copy
            .templ
            .get()
            .is_some_and(|templ| templ.role.get() == TemplateRole::Template)
        {
            pattern = crate::compat::cpp_try!(self.original_member_template(copy));
        }
        let Some(pattern) = pattern.filter(|&pattern| !ptr::eq(pattern, copy)) else {
            return Ok(None);
        };
        let Some(pattern_scope) = pattern.scope.get() else {
            return Ok(None);
        };
        let found = crate::compat::cpp_try!(self.names_.own(
            pattern_scope,
            member.base.name.borrow().must(),
            LookupFilter::Ordinary,
        ));
        let Some(binding) = found.binding else {
            return Ok(None);
        };
        if binding.kind != BindingKind::Variable {
            return Ok(None);
        }
        let Some(variable) = binding
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<VariableEntity>)
        else {
            return Ok(None);
        };
        Ok((!ptr::eq(variable.as_ref(), member)).then_some(variable))
    }
    #[inline(never)]
    pub(in super::super) fn substitute_class(
        &self,
        ty: &'a Type,
        substitution: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let entity = ty.entity.get_as::<ClassEntity>().must();
        let Some(facts) = entity.templ.get() else {
            return if self.dependent_type(ty) {
                self.substitute_member(ty, substitution)
            } else {
                Ok(Some(ty))
            };
        };
        if !facts.template_name.is_null() {
            return Ok(Some(ty));
        }
        let role = facts.role.get();
        if role == TemplateRole::Specialization
            && facts.dependent.get()
            && Self::IsStandIn(facts.pattern.get())
        {
            return self.substitute_stand_in(ty, substitution);
        }
        if role == TemplateRole::Specialization
            && facts
                .pattern
                .get()
                .and_then(|p| p.templ.get())
                .is_some_and(|t| t.alias_stand_in.get())
        {
            let mut given = TypeList::new();
            let mut arguments = TypeList::new();
            crate::compat::cpp_try!(Self::flattened_arguments(
                facts.argument_types().unwrap_or(&[]),
                &mut given,
            ));
            crate::compat::cpp_try!(self.substitute_list(
                given.as_slice(),
                substitution,
                &mut arguments,
            ));
            if Self::AnyNull(&arguments) {
                return Ok(None);
            }
            let alias = self.stand_in_alias(facts.pattern.get()).must();
            let result =
                crate::compat::cpp_try!(self.alias_specialization(alias, &mut arguments, 0));
            return match result {
                Some(result) => Ok(Some(crate::compat::cpp_try!(
                    self.types_.qualified(result, ty.cv)
                ))),
                None => Ok(None),
            };
        }
        let mut given = TypeList::new();
        let mut arguments = TypeList::new();
        let mut templ: &'a ClassEntity;
        if role == TemplateRole::Template {
            templ = entity;
            for &parameter in facts.head.get().must().parameter_list() {
                let param_ty = parameter.base.r#type.get();
                let argument = if parameter.pack.get() {
                    Some(crate::compat::cpp_try!(
                        self.types_.expansion(param_ty.must())
                    ))
                } else {
                    param_ty
                };
                crate::compat::cpp_try!(given.push(argument));
            }
            crate::compat::cpp_try!(self.substitute_list(
                given.as_slice(),
                substitution,
                &mut arguments,
            ));
        } else if role == TemplateRole::Specialization && facts.dependent.get() {
            templ = facts.pattern.get().must();
            crate::compat::cpp_try!(Self::flattened_arguments(
                facts.argument_types().unwrap_or(&[]),
                &mut given,
            ));
            crate::compat::cpp_try!(self.substitute_list(
                given.as_slice(),
                substitution,
                &mut arguments,
            ));
        } else if role == TemplateRole::Pattern {
            return self.substitute_member(ty, substitution);
        } else {
            return Ok(Some(ty));
        }
        if Self::AnyNull(&arguments) {
            return Ok(None);
        }
        if let Some(owner) = templ
            .base
            .owner
            .get()
            .filter(|owner| owner.kind == ScopeKind::Class)
        {
            let head = templ.templ.get().must().head.get().must();
            let params = head.parameter_list();
            if (params.is_empty() || substitution.depth < u32::from(params[0].depth.get()))
                && self.dependent_type(owner.entity.get().must().r#type.get().must())
            {
                let Some(member) = crate::compat::cpp_try!(
                    self.substitute_member(templ.base.r#type.get().must(), substitution,)
                ) else {
                    return Ok(None);
                };
                let Some(substituted_templ) = Self::class_template_of(member.entity.handle())
                else {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        super::super::analyzer_h::Message::new(
                            c"a substituted member template names no class template"
                        ),
                        false,
                    ));
                    return Ok(None);
                };
                templ = substituted_templ;
            }
        }
        let templ_facts = templ.templ.get().must();
        if !Self::IsStandIn(Some(templ))
            && !templ_facts.alias_stand_in.get()
            && arguments.len() < templ_facts.head.get().must().parameter_count() as usize
        {
            let head_node = self
                .types_
                .class_node(templ.base.r#type.get().must())
                .must()
                .get_same_link(|c| &c.templ)
                .must()
                .get_same_link(|t| &t.head)
                .must();
            crate::compat::cpp_try!(self.default_template_arguments(
                head_node,
                &mut arguments,
                0,
                None,
            ));
            if self.failed() {
                return Ok(None);
            }
        }
        let Some(specialization) = crate::compat::cpp_try!(self.class_specialization_ref(
            templ,
            &arguments,
            0,
            self.soft_substitution_.get() == 0,
        )) else {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                0,
                super::super::analyzer_h::Message::new(
                    c"template arguments that do not match their template's parameters"
                ),
                false,
            ));
            return Ok(None);
        };
        if role == TemplateRole::Template
            && specialization
                .as_ref()
                .templ
                .get()
                .must()
                .primary_arguments
                .get()
        {
            return Ok(Some(ty));
        }
        Ok(Some(crate::compat::cpp_try!(self.types_.qualified(
            specialization.as_ref().base.r#type.get().must(),
            ty.cv,
        ))))
    }
    #[inline(never)]
    pub(in super::super) fn substitute_bound(
        &self,
        array: &'a Type,
        given: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::entity_records_h::{DirectBoundParameter, IsPlaceholder};
        use super::super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
        use super::super::template_addresses_cpp::AddressArgument;
        use super::super::template_records_h::Substitution;
        let mut scratch = TypeList::new();
        let effective = crate::compat::cpp_try!(Self::effective_arguments(given, &mut scratch));
        let substitution = Substitution {
            depth: given.depth,
            arguments: effective,
            elements: &[],
            bound_element: None,
        };
        let Some(element) =
            crate::compat::cpp_try!(self.substitute(array.element.borrow(), &substitution))
        else {
            return Ok(None);
        };
        let named = array.owner.borrow().and_then(DirectBoundParameter);
        let direct = named.is_some_and(|named| {
            u32::from(named.depth.get()) == given.depth
                && (named.index.get() as usize) < substitution.arguments.len()
        });
        if direct {
            let argument = substitution.arguments[named.must().index.get() as usize];
            if let Some(argument) = argument
                && argument.kind == TypeKind::Value
                && !AddressArgument(argument)
            {
                let mut kind = IntegralKind::new(0, false, false, false);
                if argument.bound == 0
                    || (IntegralKindOf(argument.element_type().must(), &mut kind)
                        && kind.is_signed
                        && (argument.bound as i64) < 0)
                {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        0,
                        super::super::analyzer_h::Message::new(c"an array bound is not positive"),
                        false,
                    ));
                    return Ok(None);
                }
                return self.checked_array(element, argument.bound, 0, false);
            }
            if let Some(argument) = argument
                && argument.kind == TypeKind::TemplateParameter
                && let Some(param) = argument.entity.get_as::<TemplateParameterEntity>()
                && param.non_type.get()
                && !IsPlaceholder(param)
            {
                return Ok(Some(crate::compat::cpp_try!(self.types_.array(
                    element,
                    0,
                    Some(argument),
                ))));
            }
        }
        let placeholder = array
            .owner_type()
            .must()
            .entity
            .get_as::<TemplateParameterEntity>()
            .must();
        if !IsPlaceholder(placeholder) {
            return Ok(Some(crate::compat::cpp_try!(self.types_.array(
                element,
                0,
                array.owner.borrow(),
            ))));
        }
        let first = if direct {
            usize::from(named.must().index.get())
        } else {
            0
        };
        let past = if direct {
            first + 1
        } else {
            substitution.arguments.len()
        };
        for &argument in &substitution.arguments[first..past] {
            if argument.is_none_or(|arg| self.dependent_type(arg)) {
                return Ok(Some(crate::compat::cpp_try!(self.types_.array(
                    element,
                    0,
                    array.owner.borrow(),
                ))));
            }
        }
        if placeholder
            .named
            .get()
            .is_some_and(|named_param| u32::from(named_param.depth.get()) != given.depth)
        {
            return Ok(Some(crate::compat::cpp_try!(self.types_.array(
                element,
                0,
                array.owner.borrow(),
            ))));
        }
        let scope_node = crate::compat::cpp_try!(
            self.substituted_scope(
                self.arena_
                    .own_graph(placeholder.expression_scope.handle().must(),),
                &substitution,
                Some(placeholder),
                None,
            )
        );
        let scope = scope_node.as_ref();
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(scope)));
        let packs = expander.get();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let copy =
            crate::compat::cpp_try!(cloner.expr(placeholder.expression.node()).map_err(|e| {
                match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                }
            }));
        if self.failed() {
            return Ok(None);
        }
        let copy = copy.must();
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            copy.location,
        ));
        let bound = crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            true,
            placeholder.ordinal.get(),
            || self.array_bound(copy, scope_node, None, None),
        ));
        if self.failed() {
            return Ok(None);
        }
        self.checked_array(element, bound, copy.location, false)
    }
    #[inline(never)]
    pub(in super::super) fn substitute_vector_size(
        &self,
        vector: &'a Type,
        given: &super::super::template_records_h::Substitution<'_, 'a>,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::template_records_h::Substitution;
        let mut scratch = TypeList::new();
        let effective = crate::compat::cpp_try!(Self::effective_arguments(given, &mut scratch));
        let substitution = Substitution {
            depth: given.depth,
            arguments: effective,
            elements: &[],
            bound_element: None,
        };
        let Some(lane) =
            crate::compat::cpp_try!(self.substitute(vector.element.borrow(), &substitution))
        else {
            return Ok(None);
        };
        for &argument in substitution.arguments {
            if argument.is_none_or(|arg| self.dependent_type(arg)) {
                return Ok(Some(crate::compat::cpp_try!(self.types_.vector_with_kind(
                    lane,
                    0,
                    vector.owner.borrow(),
                    vector.variadic,
                    vector.extended_vector(),
                ))));
            }
        }
        let placeholder = vector
            .owner_type()
            .must()
            .entity
            .get_as::<TemplateParameterEntity>()
            .must();
        let scope_node = crate::compat::cpp_try!(
            self.substituted_scope(
                self.arena_
                    .own_graph(placeholder.expression_scope.handle().must(),),
                &substitution,
                Some(placeholder),
                None,
            )
        );
        let scope = scope_node.as_ref();
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(scope)));
        let packs = expander.get();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let copy =
            crate::compat::cpp_try!(cloner.expr(placeholder.expression.node()).map_err(|e| {
                match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                }
            }));
        if self.failed() {
            return Ok(None);
        }
        let copy = copy.must();
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            copy.location,
        ));
        let size = crate::compat::cpp_try!(InstantiationContext::with(
            self,
            depth,
            true,
            placeholder.ordinal.get(),
            || self.array_bound(copy, scope_node, None, None),
        ));
        if self.failed() {
            return Ok(None);
        }
        self.checked_vector(lane, size, vector.variadic, copy.location)
    }
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_cold_class_instantiation(
        &self,
        entity_node: ArenaNode<'a, ClassEntity>,
        facts_node: ArenaNode<'a, super::super::template_records_h::ClassTemplateFacts>,
        pattern_class_node: ArenaNode<'a, ClassEntity>,
        primary_pattern_node: ArenaNode<'a, super::super::template_records_h::ClassTemplateFacts>,
        facts_args: &[Option<&'a Type>],
        mut partial_match: Option<ArenaNode<'a, ClassEntity>>,
        deduced: &mut TypeList<'a>,
        is_spec: bool,
    ) -> Result<Option<ClassSubstitution<'a>>, AnalyzerFailure> {
        let facts = facts_node.as_ref();
        let pattern_class = pattern_class_node.as_ref();
        let mut pattern = primary_pattern_node.as_ref();
        let instance = if is_spec
            && let Some(owner) = pattern_class.base.owner.get()
            && owner.kind == ScopeKind::Class
        {
            owner.entity.get_as::<ClassEntity>()
        } else {
            None
        };
        let declared_partial = partial_match;
        let deferred_partial = partial_match
            .filter(|p| {
                p.as_ref()
                    .templ
                    .get()
                    .is_none_or(|t| t.definition.is_null())
            })
            .and_then(|p| {
                p.get_same_link(|c| &c.templ)
                    .and_then(|t| t.get_same_link(|t| &t.partial))
            });
        if deferred_partial.is_some() {
            partial_match = deferred_partial;
        }
        let mut member = if partial_match.is_none_or(|p| {
            p.as_ref()
                .templ
                .get()
                .is_none_or(|t| t.definition.is_null())
        }) && instance.is_some()
        {
            crate::compat::cpp_try!(self.pattern_member_template(pattern_class))
        } else {
            None
        };
        let mut level = 0u32;
        while let Some(m) = member
            && let Some(m_templ) = m.templ.get()
            && m_templ.partials.is_null()
            && m_templ.partial_positions.get() == 0
            && level < 64
        {
            let outer = crate::compat::cpp_try!(self.original_member_template(m));
            member = outer.filter(|&o| !ptr::eq(o, m));
            level = level.wrapping_add(1);
        }
        let outside_match = if let Some(m) = member
            && let Some(m_templ) = m.templ.get()
            && (!m_templ.partials.is_null() || m_templ.partial_positions.get() != 0)
        {
            let m_node = self.types_.class_node(m.base.r#type.get().must()).must();
            crate::compat::cpp_try!(self.matching_partial(m_node, facts_args, deduced, instance))
        } else {
            None
        };
        let outside_partial = deferred_partial.is_some() || outside_match.is_some();
        if outside_match.is_some() {
            partial_match = outside_match;
        }
        let partial = partial_match.map(ArenaNode::as_ref);
        if let Some(p) = partial {
            pattern = p.templ.get().must();
        }
        let outside = if pattern.definition.is_null() && partial.is_none() && is_spec {
            crate::compat::cpp_try!(self.outside_member_template(pattern_class))
        } else {
            None
        };
        let outside_member = if outside.is_none() && pattern.definition.is_null() && !is_spec {
            crate::compat::cpp_try!(self.outside_member_class(pattern_class))
        } else {
            None
        };
        if let Some(o) = outside {
            pattern = o.templ.get().must();
        } else if let Some(om) = outside_member {
            pattern = om.templ.get().must();
        }
        let Some(def) = pattern.definition.ref_node() else {
            facts.definition_state.set(FactState::NotStarted);
            if partial.is_none()
                && outside.is_none()
                && is_spec
                && self.is_initializer_list_template(Some(pattern_class))
            {
                facts.definition_state.set(FactState::Done);
                crate::compat::cpp_try!(self.builtin_initializer_list(entity_node));
            }
            return Ok(None);
        };
        let partial_node = partial_match.or_else(|| {
            outside
                .or(outside_member)
                .map(|c| self.types_.class_node(c.base.r#type.get().must()).must())
        });
        facts_node.set_same_link(|f| &f.partial, partial_node);
        let pattern_owner_node = partial_node.unwrap_or(pattern_class_node);
        let pattern_facts_node = pattern_owner_node.get_same_link(|c| &c.templ).must();
        let pattern_scope = pattern_owner_node.get_same_link(|c| &c.scope);
        if partial.is_some() {
            crate::compat::cpp_try!(self.partial_deduced_index_.set(
                ptr::from_ref(facts).cast(),
                self.partial_deduced_.len() as u32,
            ));
            let held = crate::compat::cpp_try!(self.arena_.copy_slice(deduced.as_slice()));
            crate::compat::cpp_try!(self.partial_deduced_.push(held));
        }
        let parent: ArenaNode<'a, Scope>;
        if let Some(_outside) = outside
            && def.name.get().is_some_and(|n| !n.qualified())
        {
            parent = crate::compat::cpp_try!(
                self.instantiation_frame(
                    primary_pattern_node
                        .get_same_link(|t| &t.definition_parameters)
                        .must(),
                    facts_args,
                    pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                    None,
                    None,
                )
            );
        } else if let Some(outside) = outside {
            parent = crate::compat::cpp_try!(self.outside_frames(
                pattern_facts_node.get_same_link(|t| &t.definition_parameters),
                facts_args,
                instance.must(),
                pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                outside.scope.get().and_then(|s| s.parent.get()),
            ));
        } else if outside_partial
            && let Some(declared_partial) = declared_partial
            && def.name.get().is_some_and(|n| !n.qualified())
        {
            parent = crate::compat::cpp_try!(
                self.instantiation_frame(
                    declared_partial
                        .get_same_link(|c| &c.templ)
                        .must()
                        .get_same_link(|t| &t.definition_parameters)
                        .must(),
                    deduced.as_slice(),
                    pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                    None,
                    None,
                )
            );
        } else if outside_partial {
            parent = crate::compat::cpp_try!(
                self.outside_frames(
                    pattern_facts_node.get_same_link(|t| &t.definition_parameters),
                    deduced.as_slice(),
                    instance.must(),
                    pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                    partial
                        .and_then(|p| p.scope.get())
                        .and_then(|s| s.parent.get()),
                )
            );
        } else if let Some(partial) = partial {
            parent = crate::compat::cpp_try!(
                self.instantiation_frame(
                    pattern_facts_node
                        .get_same_link(|t| &t.definition_parameters)
                        .must(),
                    deduced.as_slice(),
                    pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                    None,
                    None,
                )
            );
            let value = partial
                .scope
                .get()
                .and_then(|s| s.parent.get())
                .is_some_and(super::super::semantic_graph_h::Scope::bridge);
            super::super::semantic_graph_h::Scope::set_bridge(parent.as_ref(), value);
        } else if is_spec {
            parent = crate::compat::cpp_try!(
                self.instantiation_frame(
                    pattern_facts_node
                        .get_same_link(|t| &t.definition_parameters)
                        .must(),
                    facts_args,
                    pattern_class_node.get_same_link(|c| &c.base.owner).must(),
                    None,
                    None,
                )
            );
            let value = pattern_class
                .scope
                .get()
                .and_then(|s| s.parent.get())
                .is_some_and(super::super::semantic_graph_h::Scope::bridge);
            super::super::semantic_graph_h::Scope::set_bridge(parent.as_ref(), value);
        } else if pattern.definition_parameters.is_null() {
            parent = facts_node
                .get_same_link(|f| &f.enclosing)
                .must()
                .get_same_link(|c| &c.scope)
                .must();
        } else {
            let enclosing_node = facts_node.get_same_link(|f| &f.enclosing).must();
            let enclosing = enclosing_node.as_ref();
            let enclosing_scope = enclosing_node.get_same_link(|c| &c.scope).must();
            parent = crate::compat::cpp_try!(
                self.outside_frames(
                    pattern_facts_node.get_same_link(|t| &t.definition_parameters),
                    &[],
                    enclosing,
                    enclosing_scope,
                    outside_member
                        .unwrap_or(pattern_class)
                        .scope
                        .get()
                        .and_then(|s| s.parent.get()),
                )
            );
        }
        Ok(Some((
            def,
            pattern_scope,
            parent,
            pattern.definition_ordinal().get(),
        )))
    }
    #[inline(never)]
    pub(in super::super) fn complete_class(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(facts) = entity.templ.get()
            && facts.definition_state.get() == FactState::NotStarted
            && !facts.dependent.get()
            && (facts.role.get() == TemplateRole::Specialization
                || facts.role.get() == TemplateRole::MemberInstance)
        {
            'instantiate: {
                let entity_node = req(self.types_.class_node(req(entity.base.r#type.get())));
                let facts_node = req(entity_node.get_same_link(|c| &c.templ));
                let pattern_class_node = req(facts_node.get_same_link(|f| &f.pattern));
                let Some(primary_pattern_node) = pattern_class_node.get_same_link(|c| &c.templ)
                else {
                    break 'instantiate;
                };
                facts.definition_state.set(FactState::InProgress);
                let is_spec = facts.role.get() == TemplateRole::Specialization;
                let pattern_class = pattern_class_node.as_ref();
                let primary_pattern = primary_pattern_node.as_ref();
                let facts_args = facts.argument_types().unwrap_or(&[]);
                let mut deduced = TypeList::new();
                let partial_match = if is_spec
                    && (!primary_pattern.partials.is_null()
                        || primary_pattern.partial_positions.get() != 0)
                {
                    crate::compat::cpp_try!(self.matching_partial(
                        pattern_class_node,
                        facts_args,
                        &mut deduced,
                        None,
                    ))
                } else {
                    None
                };
                let (def, pattern_scope, parent, def_ordinal) = if let Some(p_node) = partial_match
                    && let Some(p_facts_node) = p_node.get_same_link(|c| &c.templ)
                    && let Some(def) = p_facts_node.as_ref().definition.ref_node()
                {
                    facts_node.set_same_link(|f| &f.partial, Some(p_node));
                    crate::compat::cpp_try!(self.partial_deduced_index_.set(
                        ptr::from_ref(facts).cast(),
                        self.partial_deduced_.len() as u32,
                    ));
                    let held = crate::compat::cpp_try!(self.arena_.copy_slice(deduced.as_slice()));
                    crate::compat::cpp_try!(self.partial_deduced_.push(held));
                    let parent = crate::compat::cpp_try!(self.instantiation_frame(
                        req(p_facts_node.get_same_link(|t| &t.definition_parameters)),
                        deduced.as_slice(),
                        req(pattern_class_node.get_same_link(|c| &c.base.owner)),
                        None,
                        None,
                    ));
                    let pattern_scope = p_node.get_same_link(|c| &c.scope);
                    let value = pattern_scope
                        .and_then(|s| s.as_ref().parent.get())
                        .is_some_and(super::super::semantic_graph_h::Scope::bridge);
                    super::super::semantic_graph_h::Scope::set_bridge(parent.as_ref(), value);
                    (
                        def,
                        pattern_scope,
                        parent,
                        p_facts_node.as_ref().definition_ordinal().get(),
                    )
                } else if partial_match.is_none()
                    && let Some(def) = primary_pattern.definition.ref_node()
                    && if is_spec {
                        pattern_class
                            .base
                            .owner
                            .get()
                            .is_none_or(|owner| owner.kind != ScopeKind::Class)
                    } else {
                        primary_pattern.definition_parameters.is_null()
                    }
                {
                    facts_node.set_same_link(|f| &f.partial, None);
                    let pattern_scope = pattern_class_node.get_same_link(|c| &c.scope);
                    let parent = if is_spec {
                        let parent = crate::compat::cpp_try!(self.instantiation_frame(
                            req(primary_pattern_node.get_same_link(|t| &t.definition_parameters)),
                            facts_args,
                            req(pattern_class_node.get_same_link(|c| &c.base.owner)),
                            None,
                            None,
                        ));
                        let value = pattern_scope
                            .and_then(|s| s.as_ref().parent.get())
                            .is_some_and(super::super::semantic_graph_h::Scope::bridge);
                        super::super::semantic_graph_h::Scope::set_bridge(parent.as_ref(), value);
                        parent
                    } else {
                        req(req(facts_node.get_same_link(|f| &f.enclosing))
                            .get_same_link(|c| &c.scope))
                    };
                    (
                        def,
                        pattern_scope,
                        parent,
                        primary_pattern.definition_ordinal().get(),
                    )
                } else {
                    let Some(resolved) =
                        crate::compat::cpp_try!(self.resolve_cold_class_instantiation(
                            entity_node,
                            facts_node,
                            pattern_class_node,
                            primary_pattern_node,
                            facts_args,
                            partial_match,
                            &mut deduced,
                            is_spec,
                        ))
                    else {
                        break 'instantiate;
                    };
                    resolved
                };
                let mut expander =
                    crate::compat::cpp_try!(FrameExpander::new(self, Some(parent.as_ref())));
                let packs = expander.get();
                let mut cloner = SyntaxCloner::<AnalyzerFailure>::new(
                    self.arena_.as_discard_arena(),
                    false,
                    packs,
                );
                let copy = req(crate::compat::cpp_try!(
                    cloner
                        .class_specifier(Some(def))
                        .map_err(|e| match e.into_kind() {
                            CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                            CloneFailureKind::Expansion(e) => e,
                        })
                ));
                crate::compat::cpp_try!(Self::check_stack(self, def.location));
                let depth = crate::compat::cpp_try!(Self::enter_instantiation(
                    self,
                    facts.depth.get().wrapping_add(1),
                    def.location,
                ));
                crate::compat::cpp_try!(InstantiationContext::with(
                    self,
                    depth,
                    false,
                    def_ordinal,
                    || -> Result<(), AnalyzerFailure> {
                        let first_enum = self.pending_member_enums_.len();
                        crate::compat::cpp_try!(self.class_instantiations_.push(
                            super::super::analyzer_h::ClassInstantiation {
                                entity: entity_node,
                                pattern: def,
                                copy,
                                declared: 0,
                                linked: 0,
                            },
                        ));
                        crate::compat::cpp_try!(self.class_body(
                            entity_node,
                            copy,
                            Some(parent),
                            None,
                        ));
                        self.class_instantiations_.pop();
                        crate::compat::cpp_try!(self.link_member_patterns(
                            entity_node.get_same_link(|c| &c.scope),
                            pattern_scope,
                            def,
                            copy,
                            0,
                            u32::MAX,
                        ));
                        let mut i = first_enum;
                        while i < self.pending_member_enums_.len() {
                            let member = self.pending_member_enums_.at(i);
                            crate::compat::cpp_try!(self.instantiate_member_enum(member));
                            i = i.wrapping_add(1);
                        }
                        self.pending_member_enums_.truncate(first_enum);
                        Ok(())
                    },
                ));
                facts.definition_state.set(FactState::Done);
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.graph_
                        .instantiated_classes
                        .set(self.graph_.instantiated_classes.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.graph_
                        .instantiated_classes
                        .update(|mut counter| *counter.pre_increment());
                }
            }
        }
        if !entity.complete.get() {
            self.incomplete_classes_seen_
                .set(self.incomplete_classes_seen_.get().wrapping_add(1));
        }
        Ok(entity.complete.get())
    }
}
impl<'a> super::super::analyzer_h::Analyzer<'a> {
    #[inline(never)]
    pub(in super::super) fn template_argument(
        &self,
        argument: &'a super::super::ast_names_h::TemplateArgument,
        scope: ArenaNode<'a, Scope>,
        location: u32,
        target: Option<&'a Type>,
        unknown: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::ast_expressions_h::{ExprKind, IdExpr};
        use super::super::conversions_h::IsIntegralOrUnscopedEnum;
        use super::super::lookup_h::LookupFilter;
        use super::super::semantic_graph_h::BindingKind;
        use super::super::template_records_h::IsDependentMember;
        let r#type;
        if let Some(type_id) = argument.r#type.get() {
            r#type = crate::compat::cpp_try!(self.type_id(type_id.get(), scope));
            if r#type.is_none() {
                return Ok(None);
            }
        } else if let Some(expr) = argument.expression.get()
            && expr.kind == ExprKind::Id
        {
            let name = expr.cast::<IdExpr>().get().name.get().must().get();
            let result =
                crate::compat::cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
            if self.failed() {
                return Ok(None);
            }
            let binding = result.binding.must();
            let kind = binding.kind;
            if kind == BindingKind::TemplateValue {
                return Ok(binding.as_ref().entity.get().and_then(|e| e.r#type.get()));
            }
            if self.semantic()
                && self.template_depth_.get() != 0
                && target.is_some_and(IsIntegralOrUnscopedEnum)
                && kind == BindingKind::Variable
                && let Some(variable) = binding.as_ref().entity.get_as::<VariableEntity>()
            {
                let var_ty = variable.base.r#type.get();
                let cls = var_ty.and_then(|ty| ty.unqualified_type().class_entity());
                if variable.is_static.get()
                    && variable.is_constexpr.get()
                    && variable.constant.get() == ConstantState::Object
                    && let Some(cls) = cls
                    && !var_ty.is_some_and(|ty| self.dependent_type(ty))
                {
                    let conversion = crate::compat::cpp_try!(self.unique_conversion(
                        cls,
                        IsIntegralOrUnscopedEnum,
                        None,
                    ));
                    if let Some(conversion) = conversion
                        && conversion.is_constexpr.get()
                        && conversion.public_special_access.get()
                        && conversion.base.owner.ptr() == cls.scope.ptr()
                    {
                        let depth = self.template_depth_.get();
                        self.template_depth_.set(0);
                        let value = crate::compat::cpp_try!(
                            self.fixed_template_value(argument, scope, target, unknown)
                        );
                        self.template_depth_.set(depth);
                        return Ok(value);
                    }
                }
            }
            let dependent = (name.qualified() && self.last_prefix_.get().dependent.is_some())
                || (!name.last_component().template_keyword && IsDependentMember(binding.as_ref()));
            if dependent {
                name.dependent_qualifier.set(true);
            } else if name.dependent_qualifier.get()
                && (kind == BindingKind::Type || kind == BindingKind::TypeAlias)
            {
                return Err(Self::error(
                    self,
                    name.location,
                    super::super::analyzer_h::Message::new(
                        c"a dependent qualified name names a type only with typename",
                    ),
                ));
            }
            if (kind != BindingKind::Type && kind != BindingKind::TypeAlias) || dependent {
                return self.fixed_template_value(argument, scope, target, unknown);
            }
            r#type = crate::compat::cpp_try!(self.binding_type(binding.as_ref(), name.location));
        } else {
            return self.fixed_template_value(argument, scope, target, unknown);
        }
        if r#type
            .zip(self.auto_placeholder_ref())
            .is_some_and(|(a, b)| ptr::eq(a, b))
        {
            return Err(Self::error(
                self,
                location,
                super::super::analyzer_h::Message::new(c"auto as a template argument"),
            ));
        }
        Ok(r#type)
    }
    pub(in super::super) fn fixed_template_value(
        &self,
        argument: &'a super::super::ast_names_h::TemplateArgument,
        scope: ArenaNode<'a, Scope>,
        target: Option<&'a Type>,
        unknown: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::analyzer_h::FixedTemplateValue;
        let fixed_index = argument.fixed_value.get();
        if fixed_index != 0 {
            let fixed = self.fixed_template_values_.at((fixed_index - 1) as usize);
            if fixed.target.map_or(ptr::null(), ptr::from_ref)
                == target.map_or(ptr::null(), ptr::from_ref)
                && fixed.unknown == unknown
            {
                return Ok(fixed.value);
            }
        }
        let uses = self.names_.dependent_uses();
        let values = self.names_.value_parameter_uses();
        let expr = argument.expression.get().must();
        let value = crate::compat::cpp_try!(self.template_value(expr, scope, target, unknown));
        if value.is_some_and(|v| v.kind == TypeKind::Value)
            && self.template_depth_.get() != 0
            && self.body_field(|body| &body.pattern).unwrap_or(false)
            && !argument.pack
            && self.names_.dependent_uses() == uses
            && self.names_.value_parameter_uses() == values
        {
            crate::compat::cpp_try!(self.fixed_template_values_.push(FixedTemplateValue {
                value,
                target,
                unknown,
            }));
            argument
                .fixed_value
                .set(self.fixed_template_values_.len() as u32);
        }
        Ok(value)
    }
    #[inline(never)]
    pub(in super::super) fn template_value(
        &self,
        expr: Node<'a, super::super::ast_expressions_h::Expr>,
        scope: ArenaNode<'a, Scope>,
        mut target: Option<&'a Type>,
        unknown: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::analysis_records_h::BodyContext;
        use super::super::conversions_h::IsIntegralOrUnscopedEnum;
        use super::super::expression_facts_h::kOverloadSet;
        use super::super::integral_arithmetic_h::IsIntegralType;
        use super::super::semantic_types_h::{Constant, DeducedClassParameter};
        use super::super::template_addresses_cpp::AddressParameterType;
        if self.template_depth_.get() == 0
            && let Some(target_ty) = target
            && !self.holds_auto(Some(target_ty))
            && self.dependent_type(target_ty)
        {
            return self.dependent_expression(
                expr,
                scope,
                true,
                (Some(target_ty), self.semantic()),
                None,
                false,
            );
        }
        if self.semantic() && self.template_depth_.get() == 0 {
            let deducing = target.is_some() && self.holds_auto(target);
            let mut address = target.is_some_and(AddressParameterType);
            let values = self.names_.value_parameter_uses();
            self.template_arguments_
                .set(self.template_arguments_.get().wrapping_add(1));
            crate::compat::cpp_try!(self.constant_operand(expr, scope, !address));
            self.template_arguments_
                .set(self.template_arguments_.get().wrapping_sub(1));
            if self.failed() {
                return Ok(None);
            }
            if deducing {
                let target_ty = target.must();
                let from = expr.get().facts.get();
                let Some(from) =
                    from.filter(|f| !f.r#type.is_null() && (f.flags() & kOverloadSet) == 0)
                else {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.location,
                        super::super::analyzer_h::Message::new(
                            c"a placeholder template argument has no deducible type"
                        ),
                        false,
                    ));
                    return Ok(None);
                };
                if self
                    .decltype_auto_placeholder_ref()
                    .is_some_and(|p| ptr::eq(target_ty, p))
                {
                    target = crate::compat::cpp_try!(self.decltype_result(expr, from));
                } else {
                    let mut deduced = crate::compat::cpp_try!(TypeList::try_with_len(1, None));
                    let auto_placeholder = self.auto_placeholder_ref().must();
                    let pattern =
                        crate::compat::cpp_try!(self.replaced_auto(target_ty, auto_placeholder, 0));
                    if !crate::compat::cpp_try!(self.deduce_argument(
                        pattern,
                        from.r#type.get().must(),
                        from.category(),
                        0,
                        &mut deduced,
                    )) || deduced[0].is_none()
                    {
                        crate::compat::cpp_try!(Self::substitution_error(
                            self,
                            expr.location,
                            super::super::analyzer_h::Message::new(
                                c"non-type template parameter placeholder deduction failed"
                            ),
                            false,
                        ));
                        return Ok(None);
                    }
                    let deduced_ty = deduced[0].must();
                    target = Some(crate::compat::cpp_try!(
                        self.replaced_auto(target_ty, deduced_ty, 0)
                    ));
                }
                address = target.is_some_and(AddressParameterType);
            }
            if self.names_.value_parameter_uses() != values {
                self.names_.note_dependent_use();
            }
            let facts = expr.get().facts.get();
            if self.cxx20_.get()
                && let Some(target_ty) = target
                && (target_ty.unqualified_type().class_entity().is_some()
                    || DeducedClassParameter(target_ty))
            {
                return self.class_template_argument(expr, scope, Some(target_ty));
            }
            if address
                || (target.is_none()
                    && facts.and_then(|f| f.r#type.get()).is_some_and(|expr_ty| {
                        !IsIntegralType(expr_ty)
                            && expr_ty.unqualified_type().kind != TypeKind::Enum
                            && expr_ty.unqualified_type().class_entity().is_none()
                    }))
            {
                return self.address_argument(expr, target);
            }
            if unknown && Self::NamesLinkedObject(Some(expr)) {
                return self.address_argument(expr, None);
            }
            let cls = facts
                .and_then(|f| f.r#type.get())
                .and_then(|ty| ty.unqualified_type().class_entity());
            if target.is_none()
                && let Some(cls) = cls
            {
                let conversion = crate::compat::cpp_try!(self.unique_conversion(
                    cls,
                    IsIntegralOrUnscopedEnum,
                    facts.map(crate::compat::node::DraftView::from_ref),
                ));
                let result = conversion.and_then(|conversion| {
                    conversion
                        .as_ref()
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .element_type()
                });
                if let Some(result) = result {
                    target = Some(if result.is_reference() {
                        result.element_type().must().unqualified_type()
                    } else {
                        result.unqualified_type()
                    });
                } else if self.cxx20_.get()
                    && let Some(expr_ty) = facts.and_then(|f| f.r#type.get())
                    && crate::compat::cpp_try!(self.structural_class_type(expr_ty))
                {
                    return self.class_template_argument(expr, scope, None);
                }
            }
            if let Some(target_ty) = target
                && cls.is_some()
            {
                let conversion = self.with_body_context_if_null(BodyContext::zeroed, || {
                    self.convert_node(expr, target_ty, false, false)
                })?;
                let Some(conversion) = conversion else {
                    return Ok(None);
                };
                // Test representability before the selected conversion's second sequence.
                let before = conversion.as_view_before_after();
                let mut converted = Constant::zero();
                if !crate::compat::cpp_try!(self.narrowing_constant(
                    expr,
                    Some(before),
                    scope,
                    Some(&mut converted),
                    None,
                )) {
                    crate::compat::cpp_try!(Self::substitution_error(
                        self,
                        expr.location,
                        super::super::analyzer_h::Message::new(
                            c"a template argument that is not a constant expression"
                        ),
                        false,
                    ));
                    return Ok(None);
                }
                return Ok(Some(crate::compat::cpp_try!(self.types_.value(
                    converted.r#type.must().unqualified_type(),
                    converted.bits,
                ))));
            }
        }
        self.constant_template_value(expr, target, scope, unknown)
    }

    fn constant_template_value(
        &self,
        expr: Node<'a, super::super::ast_expressions_h::Expr>,
        target: Option<&'a Type>,
        scope: ArenaNode<'a, Scope>,
        unknown: bool,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        use super::super::{
            integral_arithmetic_h::{IntegralKind, IntegralKindOf},
            semantic_types_h::Constant,
            template_addresses_cpp::AddressParameterType,
        };
        let mut value = Constant::zero();
        if crate::compat::cpp_try!(self.constant_value(
            Some(expr),
            Some(scope),
            &mut value,
            self.template_depth_.get() == 0 && self.soft_substitution_.get() == 0,
        )) {
            let value_type = value.r#type.must();
            let mut kind = IntegralKind::new(0, false, false, false);
            if !IntegralKindOf(value_type, &mut kind) {
                return Err(Self::error(
                    self,
                    expr.location,
                    super::super::analyzer_h::Message::new(
                        c"a non-type template argument of non-integral type is not supported here",
                    ),
                ));
            }
            return Ok(Some(crate::compat::cpp_try!(
                self.types_.value(value_type.unqualified_type(), value.bits)
            )));
        }
        if self.template_depth_.get() == 0 {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                expr.location,
                super::super::analyzer_h::Message::new(
                    c"a template argument that is not a constant expression"
                ),
                false,
            ));
            return Ok(None);
        }
        let dependent_target =
            target.filter(|&ty| AddressParameterType(ty) || self.dependent_type(ty));
        let r#type = crate::compat::cpp_try!(self.dependent_expression(
            expr,
            scope,
            true,
            (dependent_target, self.semantic()),
            target,
            unknown,
        ));
        let Some(ty) = r#type.filter(|ty| ty.kind == TypeKind::TemplateParameter) else {
            return Ok(r#type);
        };
        let placeholder = ty.entity.get_as::<TemplateParameterEntity>().must();
        if !placeholder.fixed.get() {
            return Ok(r#type);
        }
        if placeholder.fixed_value.is_null()
            || placeholder.fixed_target.ptr().cast_const()
                != target.map_or(ptr::null(), ptr::from_ref)
            || unknown
        {
            let depth = self.template_depth_.get();
            self.template_depth_.set(0);
            let value = crate::compat::cpp_try!(self.template_value(expr, scope, target, unknown));
            self.template_depth_.set(depth);
            let Some(value) = value else {
                return Ok(None);
            };
            let placeholder_in = self.arena_.own_ref(placeholder);
            placeholder_in.set_link_ref(|p| &p.fixed_value, Some(value));
            placeholder_in.set_link_ref(|p| &p.fixed_target, target);
        }
        Ok(placeholder.fixed_value.get())
    }
}

type ClassSubstitution<'a> = (
    RefNode<'a, ClassSpecifier>,
    Option<ArenaNode<'a, Scope>>,
    ArenaNode<'a, Scope>,
    u32,
);
