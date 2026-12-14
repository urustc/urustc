//! Translation of dev/src/sema/class_templates.cpp.
//! Instantiation owners retain the original independent semantic phase demands.
#![forbid(unsafe_code)]
use super::analyzer_keys_h::{PlaceholderHash, PlaceholderKey};
use super::ast_clone_h::{CloneFailureKind, SyntaxCloner};
use super::ast_declarations_h::{ClassSpecifier, EnumSpecifier};
use super::entity_records_h::TemplateParameterEntity;
use super::entity_records_h::{
    ConstantState, Entity, EntityKind, EnumEntity, FactState, VariableEntity,
};
use super::function_records_h::{FunctionEntity, pattern_view};
use super::pointer_map_h::PointerMap;
use super::template_packs_h::FrameExpander;
use super::template_records_h::TemplateHead;
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::{all_some_refs, refs_as_opt_refs};
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, OptChild, OptRef, RefNode};

#[inline(always)]
fn req<T>(opt: Option<T>) -> T {
    match opt {
        Some(v) => v,
        None => super::analyzer_calls_cpp::missing_invariant(),
    }
}

struct MemberBindingCursor<'a> {
    scope: Option<ArenaNode<'a, Scope>>,
    bindings: Option<ArenaNode<'a, Binding>>,
    children: Option<ArenaNode<'a, Scope>>,
}

impl<'a> MemberBindingCursor<'a> {
    #[inline(always)]
    fn new(scope: Option<ArenaNode<'a, Scope>>) -> Self {
        Self {
            scope,
            bindings: scope.and_then(|s| s.get_same_link(|s| &s.bindings)),
            children: scope.and_then(|s| s.get_same_link(|s| &s.children)),
        }
    }

    #[inline(always)]
    fn resolve(
        &mut self,
        analyzer: &Analyzer<'a>,
        target: GraphRef<'a, Binding>,
        templated: bool,
    ) -> ArenaNode<'a, Binding> {
        let target_ref = target.get();
        if !templated && let Some(node) = self.bindings {
            let next = node.get_same_link(|b| &b.next);
            if ptr::eq(node.as_ref(), target_ref) {
                self.bindings = next;
                return node;
            }
            if let Some(next_node) = next
                && ptr::eq(next_node.as_ref(), target_ref)
            {
                self.bindings = next_node.get_same_link(|b| &b.next);
                return next_node;
            }
        }
        self.resolve_slow(analyzer, target, templated)
    }

    #[cold]
    #[inline(never)]
    fn resolve_slow(
        &mut self,
        analyzer: &Analyzer<'a>,
        target: GraphRef<'a, Binding>,
        templated: bool,
    ) -> ArenaNode<'a, Binding> {
        let target_ref = target.get();
        if let Some(scope) = self.scope
            && ptr::eq(target_ref.declared_in.ptr(), scope.as_ptr())
        {
            if templated {
                let mut scan = self.children;
                while let Some(child) = scan {
                    let next = child.get_same_link(|s| &s.next_sibling);
                    if child.as_ref().kind == ScopeKind::TemplateParameters {
                        if let Some(last) = child.get_same_link(|s| &s.last_binding)
                            && ptr::eq(last.as_ref(), target_ref)
                        {
                            self.children = next;
                            return last;
                        }
                        let mut b = child.get_same_link(|s| &s.bindings);
                        while let Some(node) = b {
                            if ptr::eq(node.as_ref(), target_ref) {
                                self.children = next;
                                return node;
                            }
                            b = node.get_same_link(|b| &b.next);
                        }
                    }
                    scan = next;
                }
            } else {
                let mut scan = self.bindings;
                while let Some(node) = scan {
                    let next = node.get_same_link(|b| &b.next);
                    if ptr::eq(node.as_ref(), target_ref) {
                        self.bindings = next;
                        return node;
                    }
                    scan = next;
                }
            }
        }
        if let Some(function) = target_ref.entity.get_as::<FunctionEntity>()
            && let Some(owner) = function.base.owner.get()
            && let Some(name) = function.base.name.borrow()
        {
            let shape = if function.templated.get() {
                function
                    .templ
                    .get()
                    .and_then(|t| t.head.get())
                    .map_or(ptr::null(), |h| h.shape.ptr())
            } else {
                ptr::null()
            };
            if let Some(node) =
                analyzer
                    .names_
                    .overload(owner, name, function.signature.ptr(), shape)
                && let Some(binding) = node.get_same_link(|n| &n.binding)
                && ptr::eq(binding.as_ref(), target_ref)
            {
                return binding;
            }
        }
        analyzer.arena_.own_graph(target)
    }
}

fn WrittenExpansion(component: &super::ast_names_h::NameComponent) -> bool {
    use super::ast_types_h::PackPosition;
    if component.expanded {
        return true;
    }
    for argument in component.arguments.as_slice() {
        let declarator = argument
            .r#type
            .get()
            .and_then(|ty| ty.get().declarator.get());
        if argument.pack
            || declarator.is_some_and(|declarator| declarator.pack.get() != PackPosition::None)
        {
            return true;
        }
    }
    false
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn value_argument(argument: Option<&super::semantic_types_h::Type>) -> bool {
        use super::semantic_types_h::TypeKind;
        let Some(argument) = argument else {
            return false;
        };
        argument.kind == TypeKind::Value
            || ((argument.kind == TypeKind::TemplateParameter
                || argument.kind == TypeKind::BoundPack)
                && argument
                    .entity
                    .get_as::<TemplateParameterEntity>()
                    .is_some_and(|param| param.non_type.get()))
    }

    #[inline(never)]
    pub(super) fn own_arguments(
        &self,
        head: &'a TemplateHead,
        canonical: &[Option<&'a Type>],
    ) -> Result<bool, crate::compat::BadAlloc> {
        let params = head.parameter_list();
        if canonical.len() != params.len() {
            return Ok(false);
        }
        for (&declared, &arg) in params.iter().zip(canonical) {
            let mut parameter = declared.canonical.get().must().base.r#type.get().must();
            if declared.pack.get() {
                let expansion = crate::compat::cpp_try!(self.types_.expansion(parameter));
                parameter = crate::compat::cpp_try!(self.types_.pack(&[expansion]));
            }
            if !arg.is_some_and(|arg| ptr::eq(arg, parameter)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn current_instantiation(
        &self,
        templ: &'a ClassEntity,
        mut scope: Option<&'a Scope>,
    ) -> bool {
        if let Some(owner) = self.template_owner_.get()
            && (ptr::eq(owner.as_ref(), templ)
                || templ.scope.get().is_some_and(|templ_scope| {
                    Self::encloses(Some(templ_scope), owner.as_ref().base.owner.get())
                }))
        {
            return true;
        }
        let Some(templ_scope) = templ.scope.get() else {
            return false;
        };
        while let Some(current) = scope {
            if ptr::eq(current, templ_scope) {
                return true;
            }
            scope = current.parent.get();
        }
        false
    }

    pub(super) fn function_template_facts(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
    ) -> Result<ArenaNode<'a, super::function_records_h::FunctionTemplateFacts>, BadAlloc> {
        use super::function_records_h::FunctionTemplateFacts;
        if let Some(facts) = function.get_same_link(|f| &f.templ) {
            return Ok(facts);
        }
        let facts =
            crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<FunctionTemplateFacts>());
        facts.as_ref().set_depth(self.instantiation_depth_.get());
        function.set_same_link(|f| &f.templ, Some(facts));
        Ok(facts)
    }

    pub(super) fn variable_template_facts(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
    ) -> Result<ArenaNode<'a, super::template_records_h::VariableTemplateFacts>, BadAlloc> {
        use super::template_records_h::VariableTemplateFacts;
        if let Some(facts) = variable.get_same_link(|v| &v.templ) {
            return Ok(facts);
        }
        let facts =
            crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<VariableTemplateFacts>());
        variable.set_same_link(|v| &v.templ, Some(facts));
        Ok(facts)
    }
}

impl PlaceholderHash {
    pub fn hash(&self, key: &PlaceholderKey) -> usize {
        (key.qualifier as usize).wrapping_mul(0x9E3779B97F4A7C15u64 as usize) ^ key.name as usize
    }
}

struct SwapTemplateEntities<'s, 'a> {
    slot: &'s crate::compat::reentrant::Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    entities: Vec<ArenaNode<'a, TemplateParameterEntity>>,
}

impl<'s, 'a> SwapTemplateEntities<'s, 'a> {
    #[inline(always)]
    fn new(
        slot: &'s crate::compat::reentrant::Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    ) -> Self {
        let mut entities = Vec::new();
        slot.swap(&mut entities);
        Self { slot, entities }
    }
}

impl Drop for SwapTemplateEntities<'_, '_> {
    #[inline(always)]
    fn drop(&mut self) {
        self.slot.swap(&mut self.entities);
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    #[inline(never)]
    pub(super) fn template_head(
        &self,
        list: &'a super::ast_types_h::TemplateParameterList,
        scope: ArenaNode<'a, Scope>,
        parameters: &[ArenaNode<'a, TemplateParameterEntity>],
    ) -> Result<ArenaNode<'a, TemplateHead>, AnalyzerFailure> {
        use super::ast_expressions_h::Expr;
        use super::ast_types_h::TypeId;
        let head = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<TemplateHead>());
        let primary = crate::compat::cpp_try!(self.arena_.copy_node_ref_slice(parameters));
        let count = primary.len();
        let syntax_params = &list.parameters.as_slice()[..count];
        let defaults = crate::compat::cpp_try!(self.arena_.alloc_draft_slice_with::<Link<TypeId>>(
            count,
            |i| {
                let parameter = req(syntax_params[i].get()).get();
                let mut slot = DraftVal::<'a, Link<TypeId>>::zeroed();
                slot.set_link_ref_node(|l| l, parameter.default_type.get());
                slot
            },
        ))
        .publish_cell_slice();
        let default_values = crate::compat::cpp_try!(
            self.arena_
                .alloc_draft_slice_with::<Link<Expr>>(count, |i| {
                    let parameter = req(syntax_params[i].get()).get();
                    let mut slot = DraftVal::<'a, Link<Expr>>::zeroed();
                    slot.set_link_node(|l| l, parameter.default_value.get());
                    slot
                })
        )
        .publish_cell_slice();
        let default_scopes = crate::compat::cpp_try!(
            self.arena_
                .alloc_draft_slice_with::<crate::compat::arena_link::SameArenaLink<Scope>>(
                    count,
                    |i| {
                        let parameter = req(syntax_params[i].get()).get();
                        let mut slot = DraftVal::<
                            'a,
                            crate::compat::arena_link::SameArenaLink<Scope>,
                        >::zeroed();
                        let has_default =
                            !parameter.default_type.is_null() || !parameter.default_value.is_null();
                        slot.set_same_link(|l| l, if has_default { Some(scope) } else { None });
                        slot
                    },
                )
        )
        .publish_cell_slice();
        head.init_parallel_group3(
            |h| &h.parameters,
            primary,
            Some(defaults),
            Some(default_values),
            Some(default_scopes),
        );
        let head_ref = head.as_ref();
        head_ref
            .trailing_pack
            .set(if count != 0 && primary[count - 1].pack.get() {
                (count as u32).wrapping_sub(1)
            } else {
                count as u32
            });
        head_ref.set_ordinal(self.definition_point());
        if self.cxx20_.get()
            && (Self::HasTypeConstraints(list)
                || (self.current_template_constraint().is_some()
                    && self
                        .template_list_
                        .get()
                        .is_some_and(|current| ptr::eq(list, current.get()))))
        {
            crate::compat::cpp_try!(self.attach_template_constraint(head, scope, list));
        }
        Ok(head)
    }

    #[inline(never)]
    pub(super) fn default_ordinal(
        &self,
        head: &'a TemplateHead,
        index: u32,
        ordinal: u32,
    ) -> Result<(), BadAlloc> {
        let key = ptr::from_ref(head).cast();
        let mut first = self.default_ordinal_index_.find(key);
        if first == PointerMap::kMissing {
            first = self.default_ordinals_.len() as u32;
            crate::compat::cpp_try!(self.default_ordinal_index_.set(key, first));
            let count = self
                .default_ordinals_
                .len()
                .wrapping_add(head.parameter_count() as usize);
            crate::compat::cpp_try!(self.default_ordinals_.resize(count, 0));
        }
        self.default_ordinals_
            .set_at(first.wrapping_add(index) as usize, ordinal);
        Ok(())
    }

    pub(super) fn added_default_ordinal(&self, head: &TemplateHead, index: u32) -> u32 {
        let first = self.default_ordinal_index_.find(ptr::from_ref(head).cast());
        if first != PointerMap::kMissing {
            self.default_ordinals_
                .at(first.wrapping_add(index) as usize)
        } else {
            0
        }
    }

    #[inline(never)]
    pub(super) fn merge_template_head(
        &self,
        head: &'a TemplateHead,
        list: &'a super::ast_types_h::TemplateParameterList,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        use super::ast_types_h::TemplateParameterKind;
        use super::template_records_h::HasDefault;
        let params = head.parameter_list();
        let syntax_params = list.parameters.as_slice();
        if syntax_params.len() != params.len() {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"template redeclared with a different template parameter list",
                ),
            ));
        }
        if self.cxx20_.get() {
            use super::semantic_graph_h::BindingKind;
            let mut keyed = scope;
            if !params.is_empty()
                && self.template_entities_.len() == params.len()
                && self.template_entities_.at(0).depth.get() != params[0].depth.get()
            {
                let keyed_node = crate::compat::cpp_try!(self.new_scope_node(
                    ScopeKind::TemplateParameters,
                    scope.get_same_link(|s| &s.parent),
                    None,
                    None,
                    None,
                ));
                Scope::set_dumped(keyed_node.as_ref(), false);
                for (i, &earlier) in params.iter().enumerate() {
                    let Some(name) = self.template_entities_.at(i).as_ref().base.name.borrow()
                    else {
                        continue;
                    };
                    let (kind, ty) = if earlier.non_type.get() {
                        (BindingKind::TemplateValue, earlier.value_type.get())
                    } else {
                        (BindingKind::Type, earlier.base.r#type.get())
                    };
                    let earlier_entity = earlier
                        .base
                        .owner
                        .get()
                        .and_then(|owner| {
                            earlier
                                .base
                                .name
                                .borrow()
                                .and_then(|n| self.names_.find(owner, n))
                        })
                        .and_then(|entry| entry.r#type.or(entry.value))
                        .and_then(|b| b.get_same_link(|b| &b.entity))
                        .filter(|e| ptr::eq(e.as_ref(), &earlier.base))
                        .or_else(|| {
                            earlier
                                .base
                                .r#type
                                .get()
                                .and_then(|ty| ty.entity.handle())
                                .map(|h| self.arena_.own_graph(h))
                        });
                    let binding = crate::compat::cpp_try!(self.new_binding_node(
                        kind,
                        Some(name),
                        earlier_entity,
                        ty,
                    ));
                    super::semantic_graph_h::Binding::set_hidden(
                        binding.as_ref(),
                        earlier.non_type.get(),
                    );
                    crate::compat::cpp_try!(self.declare_in(keyed_node, binding));
                }
                keyed = keyed_node;
            }
            if !crate::compat::cpp_try!(self.template_constraints_equivalent(
                Some(head),
                self.current_template_constraint(),
                Some(list),
                Some(keyed),
            )) {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"template redeclared with different associated constraints",
                    ),
                ));
            }
        }
        let head_in = self.arena_.own_ref(head);
        let defaults = head_in.parallel_a(|h| &h.parameters);
        let default_values = head_in.parallel_b(|h| &h.parameters);
        let default_scopes = head_in.parallel_c(|h| &h.parameters);
        for (i, (slot, &earlier)) in syntax_params.iter().zip(params).enumerate() {
            let parameter = slot.get().must().get();
            let non_type = parameter.kind == TemplateParameterKind::NonType;
            if non_type != earlier.non_type.get()
                || Self::TemplateParameterPack(parameter) != earlier.pack.get()
                || (parameter.kind == TemplateParameterKind::Template)
                    != earlier.template_template.get()
            {
                return Err(Self::error(
                    self,
                    parameter.location,
                    super::analyzer_h::Message::new(
                        c"template redeclared with a different template parameter list",
                    ),
                ));
            }
            let again = if self.template_entities_.len() == params.len() {
                Some(self.template_entities_.at(i).as_ref())
            } else {
                None
            };
            if let Some(again) = again
                && (!crate::compat::cpp_try!(
                    self.template_parameters_match(again, earlier, None, false,)
                ) || !crate::compat::cpp_try!(
                    self.template_parameters_match(earlier, again, None, false,)
                ))
            {
                return Err(Self::error(
                    self,
                    parameter.location,
                    super::analyzer_h::Message::new(
                        c"template redeclared with a different template parameter list",
                    ),
                ));
            }
            if parameter.default_type.is_null() && parameter.default_value.is_null() {
                continue;
            }
            if HasDefault(head, i as u32) {
                return Err(Self::error(
                    self,
                    parameter.location,
                    super::analyzer_h::Message::new(c"default template argument redefined"),
                ));
            }
            defaults
                .must()
                .set_ref_node(i, parameter.default_type.get());
            default_values
                .must()
                .set_node(i, parameter.default_value.get());
            default_scopes
                .must()
                .node_at(i)
                .set_same_link(|l| l, Some(scope));
            crate::compat::cpp_try!(
                self.default_ordinal(head, i as u32, self.definition_point())
                    .map_err(AnalyzerFailure::Allocation)
            );
        }
        Ok(())
    }

    pub(super) fn check_template_defaults(
        &self,
        head: &'a TemplateHead,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        use super::template_records_h::HasDefault;
        let mut defaulted = false;
        let params = head.parameter_list();
        let count = params.len();
        for (i, &param) in params.iter().enumerate() {
            if param.pack.get() && i + 1 != count {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(c"a class template parameter pack is not last"),
                ));
            }
            if HasDefault(head, i as u32) {
                defaulted = true;
            } else if defaulted && !param.pack.get() {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a template parameter without a default follows one with a default",
                    ),
                ));
            }
        }
        Ok(())
    }

    pub(super) fn declare_class_template(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        existed: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if existed
            && entity
                .as_ref()
                .templ
                .get()
                .is_none_or(|facts| facts.role.get() != TemplateRole::Template)
        {
            return Err(Self::error(
                self,
                location,
                super::analyzer_h::Message::new(
                    c"a class template redeclares a class that is not a template",
                ),
            ));
        }
        let facts = crate::compat::cpp_try!(
            self.class_template_facts(entity, TemplateRole::Template)
                .map_err(AnalyzerFailure::Allocation)
        );
        let head = if let Some(head) = facts.as_ref().head.get() {
            let template_list = self.template_list_.get().must().get();
            let template_scope = self.template_scope_.get().must();
            crate::compat::cpp_try!(self.merge_template_head(
                head,
                template_list,
                template_scope,
                location,
            ));
            let params = head.parameter_list();
            if !params.is_empty()
                && params.len() == self.template_entities_.len()
                && self.template_entities_.at(0).depth.get() < params[0].depth.get()
            {
                let copied = crate::compat::cpp_try!(
                    self.template_entities_
                        .copy_refs_to_arena(self.arena_)
                        .map_err(AnalyzerFailure::Allocation)
                );
                self.arena_
                    .own_ref(head)
                    .replace_parallel_primary(|h| &h.parameters, copied);
            }
            head
        } else {
            let template_list = self.template_list_.get().must().get();
            let template_scope = self.template_scope_.get().must();
            let head_node = {
                let entities = SwapTemplateEntities::new(&self.template_entities_);
                crate::compat::cpp_try!(self.template_head(
                    template_list,
                    template_scope,
                    &entities.entities,
                ))
            };
            facts.set_same_link(|f| &f.head, Some(head_node));
            head_node.as_ref()
        };
        self.check_template_defaults(head, location)
    }

    #[inline(never)]
    pub(super) fn dependent_member_binding(
        &self,
        qualifier: &'a Type,
        name: &'a super::identifier_table_h::Identifier,
    ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
        use super::semantic_graph_h::BindingKind;
        let key = PlaceholderKey {
            qualifier: ptr::from_ref(qualifier),
            name: ptr::from_ref(name),
        };
        if let Some(found) = self.placeholders_.find(&key) {
            return Ok(found);
        }
        let canonical = if !ptr::eq(qualifier.canonical_type(), qualifier) {
            crate::compat::cpp_try!(self.dependent_member_binding(qualifier.canonical_type(), name))
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<TemplateParameterEntity>)
        } else {
            None
        };
        let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
            EntityKind::TemplateParameter,
            Some(name),
            None,
            None,
        ));
        entity.set_link_ref(|e| &e.qualifier, Some(qualifier));
        entity.set_same_link(|e| &e.canonical, Some(canonical.unwrap_or(entity)));
        let ty = crate::compat::cpp_try!(
            self.types_
                .named(TypeKind::TemplateParameter, entity.upcast())
        );
        entity.set_link_ref(|e| &e.base.r#type, Some(ty));
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::TypeAlias,
            Some(name),
            Some(entity.upcast()),
            Some(ty),
        ));
        Binding::set_hidden(binding.as_ref(), true);
        crate::compat::cpp_try!(self.placeholders_.insert(&key, &binding));
        Ok(binding)
    }

    pub(super) fn dependent_member(
        &self,
        qualifier: &'a Type,
        name: &'a super::identifier_table_h::Identifier,
    ) -> Result<&'a Type, BadAlloc> {
        Ok(
            crate::compat::cpp_try!(self.dependent_member_binding(qualifier, name))
                .as_ref()
                .r#type
                .get()
                .must(),
        )
    }

    #[inline(never)]
    pub(super) fn positional_parameter(
        &self,
        depth: u32,
        index: u32,
        value: bool,
        pack: bool,
    ) -> Result<ArenaNode<'a, TemplateParameterEntity>, BadAlloc> {
        let row = depth
            .wrapping_mul(4)
            .wrapping_add(u32::from(value))
            .wrapping_add(if pack { 2 } else { 0 }) as usize;
        if self.positional_.len() <= row {
            crate::compat::cpp_try!(self.positional_.resize_empty_vecs(row.wrapping_add(1)));
        }
        while self.positional_.inner_len(row) <= index as usize {
            let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                EntityKind::TemplateParameter,
                None,
                None,
                None,
            ));
            let entity_ref = entity.as_ref();
            entity_ref.depth.set(depth as u16);
            entity_ref.index.set(self.positional_.inner_len(row) as u16);
            entity_ref.non_type.set(value);
            entity_ref.pack.set(pack);
            entity.set_same_link(|e| &e.canonical, Some(entity));
            let ty = crate::compat::cpp_try!(
                self.types_
                    .named(TypeKind::TemplateParameter, entity.upcast())
            );
            entity.set_link_ref(|e| &e.base.r#type, Some(ty));
            crate::compat::cpp_try!(self.positional_.inner_push(row, entity));
        }
        Ok(self.positional_.inner_at(row, index as usize))
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn class_template_facts(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        role: TemplateRole,
    ) -> Result<ArenaNode<'a, super::template_records_h::ClassTemplateFacts>, BadAlloc> {
        use super::template_records_h::ClassTemplateFacts;
        if let Some(facts) = entity.get_same_link(|c| &c.templ) {
            return Ok(facts);
        }
        let facts = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<ClassTemplateFacts>());
        let facts_ref = facts.as_ref();
        facts_ref.role.set(role);
        facts_ref.depth.set(self.instantiation_depth_.get());
        entity.set_same_link(|c| &c.templ, Some(facts));
        if matches!(
            role,
            TemplateRole::Template | TemplateRole::Pattern | TemplateRole::Partial
        ) {
            entity.as_ref().base.r#type.get().must().dependence.set(2);
        }
        Ok(facts)
    }

    pub(super) fn enum_template_facts(
        &self,
        entity: ArenaNode<'a, EnumEntity>,
    ) -> Result<ArenaNode<'a, super::template_records_h::EnumTemplateFacts>, BadAlloc> {
        use super::template_records_h::EnumTemplateFacts;
        if let Some(facts) = entity.get_same_link(|e| &e.templ) {
            return Ok(facts);
        }
        let facts = crate::compat::cpp_try!(self.arena_.alloc_zeroed_node::<EnumTemplateFacts>());
        entity.set_same_link(|e| &e.templ, Some(facts));
        Ok(facts)
    }
}

impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn class_template_of<'e>(
        entity: Option<GraphRef<'e, Entity>>,
    ) -> Option<&'e ClassEntity> {
        let cls = entity?.downcast::<ClassEntity>()?.get();
        let facts = cls.templ.get()?;
        let role = facts.role.get();
        if role == TemplateRole::Template {
            Some(cls)
        } else if role == TemplateRole::Specialization || role == TemplateRole::Partial {
            facts.pattern.get()
        } else {
            None
        }
    }

    pub(super) fn class_template_node<'e>(
        entity: Option<ArenaNode<'e, Entity>>,
    ) -> Option<ArenaNode<'e, ClassEntity>> {
        let cls = entity?.downcast::<ClassEntity>()?;
        let facts = cls.get_same_link(|c| &c.templ)?;
        let role = facts.as_ref().role.get();
        if role == TemplateRole::Template {
            Some(cls)
        } else if role == TemplateRole::Specialization || role == TemplateRole::Partial {
            facts.get_same_link(|f| &f.pattern)
        } else {
            None
        }
    }
}

use super::analyzer_h::{Analyzer, SubstitutionFailure};
use super::declaration_records_h::PendingPrototype;
use super::instantiation_context_h::{
    InstantiationContext, InstantiationScratch, ScratchContext, SoftSubstitution,
};
use super::lookup_h::NameLookup;
use crate::compat::{BadAlloc, owned::Owned};
use std::ptr;

impl<'a> Analyzer<'a> {
    pub(super) fn enter_instantiation(
        &self,
        depth: u32,
        location: u32,
    ) -> Result<u32, AnalyzerFailure> {
        if depth > Self::kInstantiationDepthLimit {
            return Err(self.error(
                location,
                super::analyzer_h::Message::new(c"template instantiation nested too deeply"),
            ));
        }
        Ok(depth)
    }

    pub(super) fn has_dependent_bases(scope: Option<&Scope>) -> bool {
        let Some(scope) = scope else {
            return false;
        };
        scope.kind == ScopeKind::Class
            && scope
                .entity
                .get_as::<ClassEntity>()
                .is_some_and(|cls| cls.dependent_bases.get())
    }

    pub(super) fn instance_class(scope: Option<&Scope>) -> bool {
        let Some(scope) = scope else {
            return false;
        };
        if scope.kind != ScopeKind::Class {
            return false;
        }
        let Some(cls) = scope
            .entity
            .handle()
            .and_then(|e| e.downcast::<ClassEntity>())
        else {
            return false;
        };
        let Some(facts) = cls.templ.get() else {
            return false;
        };
        !facts.explicit_specialization.get()
            && (facts.role.get() == TemplateRole::Specialization
                || facts.role.get() == TemplateRole::MemberInstance)
    }

    pub(super) fn WithinInstance(mut scope: Option<&Scope>) -> bool {
        while let Some(scope_ref) = scope
            && scope_ref.kind == ScopeKind::Class
            && let Some(cls) = scope_ref
                .entity
                .handle()
                .and_then(|e| e.downcast::<ClassEntity>())
        {
            if cls
                .templ
                .get()
                .is_some_and(|facts| facts.explicit_specialization.get())
            {
                return false;
            }
            if Self::instance_class(Some(scope_ref)) {
                return true;
            }
            scope = cls.get().base.owner.get();
        }
        false
    }

    pub(super) fn SpecializedWithinInstance(mut owner: Option<&Scope>) -> bool {
        let mut specialized = false;
        while let Some(scope) = owner
            && scope.kind == ScopeKind::Class
            && let Some(entity) = scope.entity.get_as::<ClassEntity>()
        {
            if Self::instance_class(Some(scope)) {
                return specialized;
            }
            specialized = specialized
                || entity
                    .templ
                    .get()
                    .is_some_and(|facts| facts.explicit_specialization.get());
            owner = entity.base.owner.get();
        }
        false
    }

    pub(super) fn InstanceMemberTemplate(mut scope: Option<&Scope>) -> bool {
        while let Some(scope_ref) = scope
            && scope_ref.kind != ScopeKind::Class
        {
            if scope_ref.kind != ScopeKind::TemplateParameters
                && scope_ref.kind != ScopeKind::Function
            {
                return false;
            }
            scope = scope_ref.parent.get();
        }
        scope.is_some() && Self::WithinInstance(scope)
    }

    pub(super) fn define_pattern(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        specifier: RefNode<'a, ClassSpecifier>,
        parameters: Option<ArenaNode<'a, Scope>>,
    ) -> Result<(), BadAlloc> {
        let facts =
            crate::compat::cpp_try!(self.class_template_facts(entity, TemplateRole::Pattern));
        facts.set_link_ref_node(|f| &f.definition, Some(specifier));
        facts.set_same_link(|f| &f.definition_parameters, parameters);
        Ok(())
    }

    pub(super) fn definition_context(definition: &FunctionEntity) -> u32 {
        let limit = definition.definition_ordinal.get();
        let enclosing = Self::class_definition_context(definition.base.owner.get());
        if limit != 0 && enclosing > limit {
            enclosing
        } else {
            limit
        }
    }

    pub(super) fn class_definition_context(mut scope: Option<&Scope>) -> u32 {
        let mut limit = 0;
        while let Some(scope_ref) = scope
            && scope_ref.kind == ScopeKind::Class
        {
            if let Some(cls) = scope_ref.entity.get_as::<ClassEntity>()
                && let Some(templ) = cls.templ.get()
                && templ.definition_ordinal().get() > limit
            {
                limit = templ.definition_ordinal().get();
            }
            scope = scope_ref.parent.get();
        }
        limit
    }

    pub(super) fn value_binding(
        &self,
        parameter_node: ArenaNode<'a, TemplateParameterEntity>,
        argument: &'a Type,
        frame: ArenaNode<'a, Scope>,
        name: Option<&'a super::identifier_table_h::Identifier>,
    ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
        use super::entity_records_h::EnumeratorEntity;
        use super::semantic_graph_h::BindingKind;
        use super::semantic_types_h::{Constant, ConstantCell};
        let parameter = parameter_node.as_ref();
        let name = name.or_else(|| parameter.base.name.borrow());
        if argument.kind == TypeKind::Value {
            if super::semantic_types_h::ClassTemplateValue(argument) {
                return self.parameter_object_binding(parameter, argument, frame.as_ref(), name);
            }
            let element = argument.element_type();
            let constant = crate::compat::cpp_try!(self.new_entity_node::<EnumeratorEntity>(
                EntityKind::Enumerator,
                name,
                Some(frame),
                element,
            ));
            constant.set_link(|c| &c.enumeration, None);
            ConstantCell::set_in_arena(
                constant.as_in_arena(),
                |c| &c.value,
                Constant {
                    bits: argument.bound,
                    r#type: element,
                },
            );
            if super::template_addresses_cpp::AddressArgument(argument) {
                constant.set_link_ref(|c| &c.argument, Some(argument));
            }
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::Enumerator,
                name,
                Some(constant.upcast()),
                element,
            ));
            let dependent = parameter
                .value_type
                .get()
                .is_none_or(|ty| self.dependent_type(ty));
            Binding::set_dependent(binding.as_ref(), dependent);
            return Ok(binding);
        }
        let entity = if argument.kind == TypeKind::TemplateParameter {
            argument.entity.handle().map(|h| {
                let e = h.get();
                e.owner
                    .get()
                    .and_then(|o| e.name.borrow().and_then(|n| self.names_.find(o, n)))
                    .and_then(|entry| entry.r#type.or(entry.value))
                    .and_then(|b| b.get_same_link(|b| &b.entity))
                    .filter(|found| ptr::eq(found.as_ref(), e))
                    .unwrap_or_else(|| self.arena_.own_graph(h))
            })
        } else {
            parameter
                .base
                .r#type
                .get()
                .is_some_and(|ty| !ty.entity.is_null())
                .then(|| parameter_node.upcast())
        };
        self.new_binding_node(
            BindingKind::TemplateValue,
            name,
            entity,
            parameter.value_type.get(),
        )
    }
}

impl<'s, 'a> SoftSubstitution<'s, 'a> {
    pub fn new(analyzer: &'s Analyzer<'a>) -> Self {
        let outer_ = analyzer.failure_.get();
        analyzer
            .soft_substitution_
            .set(analyzer.soft_substitution_.get().wrapping_add(1));
        analyzer.failure_.set(SubstitutionFailure::empty());
        Self {
            a_: analyzer,
            outer_,
        }
    }
    pub fn failed(&self) -> bool {
        self.a_.failed()
    }
}
impl Drop for SoftSubstitution<'_, '_> {
    fn drop(&mut self) {
        if self.a_.failed() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.a_
                    .graph_
                    .substitution_failures
                    .set(self.a_.graph_.substitution_failures.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.a_
                    .graph_
                    .substitution_failures
                    .update(|mut counter| *counter.pre_increment());
            }
        }
        self.a_
            .soft_substitution_
            .set(self.a_.soft_substitution_.get().wrapping_sub(1));
        self.a_.failure_.set(self.outer_);
    }
}

impl<'s, 'a> InstantiationContext<'s, 'a> {
    #[inline(never)]
    pub(super) fn new(
        analyzer: &'s Analyzer<'a>,
        depth: u32,
        substitution: bool,
        limit: u32,
    ) -> Result<Self, BadAlloc> {
        let soft_substitution_ = analyzer.soft_substitution_.get();
        let context = Self {
            a_: analyzer,
            limit_: analyzer.names_.limit(),
            dependent_uses_: analyzer.names_.dependent_uses(),
            value_parameter_uses_: analyzer.names_.value_parameter_uses(),
            instantiation_depth_: analyzer.instantiation_depth_.get(),
            class_depth_: analyzer.class_depth_.get(),
            template_depth_: analyzer.template_depth_.get(),
            template_list_: analyzer.template_list_.get(),
            template_scope_: analyzer.template_scope_.get(),
            template_owner_: analyzer.template_owner_.get(),
            owner_specifiers_: analyzer.owner_specifiers_.get(),
            placeholder_home_: analyzer.placeholder_home_.get(),
            namespace_friend_class_: analyzer.namespace_friend_class_.get(),
            access_point_: analyzer.access_point_.get(),
            access_scope_: analyzer.access_scope_.get(),
            suppress_implicit_: analyzer.suppress_implicit_.get(),
            current_access_: analyzer.current_access_.get(),
            member_scope_: analyzer.member_scope_.get(),
            expression_scope_: analyzer.expression_scope_.get(),
            naming_class_: analyzer.naming_class_.get(),
            last_functions_: analyzer.last_functions_.get(),
            last_prefix_: analyzer.last_prefix_.get(),
            declaration_class_: analyzer.declaration_class_.get(),
            access_deferral_: analyzer.access_deferral_.get(),
            base_object_: analyzer.base_object_.get(),
            c_language_: analyzer.c_language_.get(),
            linkage_extern_: analyzer.linkage_extern_.get(),
            linkage_specified_: analyzer.linkage_specified_.get(),
            pending_prototype_: analyzer.pending_prototype_.get(),
            demanding_: analyzer.demanding_.get(),
            current_epoch_: analyzer.current_epoch_.get(),
            initializing_: analyzer.initializing_.get(),
            unevaluated_: analyzer.unevaluated_.get(),
            deferring_: analyzer.deferring_.get(),
            deferring_reserved_: analyzer.deferring_reserved_.get(),
            template_arguments_: analyzer.template_arguments_.get(),
            callee_name_: analyzer.callee_name_.get(),
            soft_substitution_,
            failure_: analyzer.failure_.get(),
            substitution_: substitution,
            direct_class_: analyzer.direct_class_.get(),
            standard_only_: analyzer.standard_only_.get(),
            explicit_specialization_: analyzer.explicit_specialization_.get(),
            lexical_limit_: analyzer.lexical_limit_.get(),
            scratch_: crate::compat::cpp_try!(ScratchContext::new(analyzer)),
        };
        analyzer.instantiation_depth_.set(depth);
        analyzer.class_depth_.set(0);
        analyzer.template_depth_.set(0);
        analyzer.template_list_.set(None);
        analyzer.template_scope_.set(None);
        analyzer.template_owner_.set(None);
        analyzer.owner_specifiers_.set(false);
        analyzer.placeholder_home_.set(None);
        analyzer.namespace_friend_class_.set(None);
        analyzer.access_point_.set(None);
        analyzer.access_scope_.set(None);
        analyzer.suppress_implicit_.set(false);
        analyzer.access_deferral_.set(None);
        analyzer.declaration_class_.set(None);
        analyzer.base_object_.set(None);
        analyzer.c_language_.set(false);
        analyzer.linkage_extern_.set(false);
        analyzer.linkage_specified_.set(false);
        analyzer.pending_prototype_.set(PendingPrototype::empty());
        analyzer.demanding_.set(None);
        analyzer.current_epoch_.set(analyzer.root_epoch_.get());
        analyzer.initializing_.set(None);
        analyzer.unevaluated_.set(0);
        analyzer.deferring_.set(0);
        analyzer.deferring_reserved_.set(0);
        analyzer.template_arguments_.set(0);
        analyzer.callee_name_.set(false);
        analyzer
            .soft_substitution_
            .set(if substitution { soft_substitution_ } else { 0 });
        analyzer.failure_.set(SubstitutionFailure::empty());
        analyzer.direct_class_.set(None);
        analyzer.standard_only_.set(false);
        analyzer.explicit_specialization_.set(false);
        analyzer.lexical_limit_.set(false);
        analyzer.names_.set_limit(if limit != 0 {
            limit
        } else {
            NameLookup::kNoLimit
        });
        Ok(context)
    }
}

impl<'s, 'a> ScratchContext<'s, 'a> {
    #[inline(never)]
    pub(super) fn new(analyzer: &'s Analyzer<'a>) -> Result<Self, BadAlloc> {
        let level = analyzer.scratch_level_.get() as usize;
        let scratch_ = match analyzer.scratch_pool_.get(level) {
            Some(entry) => entry,
            None => {
                let scratch = crate::compat::cpp_try!(Owned::try_new_with(|| {
                    Ok::<_, BadAlloc>(InstantiationScratch::new())
                }));
                // Source push_back(new ...) does not delete the new pointee if
                // vector growth throws. Retain that exact failure boundary.
                crate::compat::cpp_try!(analyzer.scratch_pool_.push_leaking_on_oom(scratch))
            }
        };
        analyzer
            .scratch_level_
            .set(analyzer.scratch_level_.get().wrapping_add(1));
        let context = Self {
            a_: analyzer,
            scratch_,
        };
        context.swap_scratch();
        Ok(context)
    }

    fn swap_scratch(&self) {
        self.scratch_.candidates.swap_with(&self.a_.candidates_);
        self.scratch_.overload_set.swap_with(&self.a_.overload_set_);
        self.scratch_.sequences.swap_with(&self.a_.sequences_);
        self.scratch_
            .argument_scratch
            .swap_with(&self.a_.argument_scratch_);
        self.scratch_.operator_set.swap_with(&self.a_.operator_set_);
        self.scratch_
            .operand_options
            .swap_with(&self.a_.operand_options_);
        self.scratch_
            .converter_scratch
            .swap_with(&self.a_.converter_scratch_);
        self.scratch_
            .adl_functions
            .swap_with(&self.a_.adl_functions_);
        self.scratch_
            .adl_namespaces
            .swap_with(&self.a_.adl_namespaces_);
        self.scratch_
            .adl_enclosing
            .swap_with(&self.a_.adl_enclosing_);
        self.scratch_.adl_pending.swap_with(&self.a_.adl_pending_);
        self.scratch_.adl_classes.swap_with(&self.a_.adl_classes_);
        self.scratch_.binary_spine.swap_with(&self.a_.binary_spine_);
    }
}
impl Drop for ScratchContext<'_, '_> {
    fn drop(&mut self) {
        self.swap_scratch();
        self.a_
            .scratch_level_
            .set(self.a_.scratch_level_.get().wrapping_sub(1));
    }
}

impl Drop for InstantiationContext<'_, '_> {
    fn drop(&mut self) {
        self.a_.instantiation_depth_.set(self.instantiation_depth_);
        self.a_.class_depth_.set(self.class_depth_);
        self.a_.template_depth_.set(self.template_depth_);
        self.a_.template_list_.set(self.template_list_);
        self.a_.template_scope_.set(self.template_scope_);
        self.a_.template_owner_.set(self.template_owner_);
        self.a_.owner_specifiers_.set(self.owner_specifiers_);
        self.a_.placeholder_home_.set(self.placeholder_home_);
        self.a_
            .namespace_friend_class_
            .set(self.namespace_friend_class_);
        self.a_.access_point_.set(self.access_point_);
        self.a_.access_scope_.set(self.access_scope_);
        self.a_.suppress_implicit_.set(self.suppress_implicit_);
        self.a_.current_access_.set(self.current_access_);
        self.a_.member_scope_.set(self.member_scope_);
        self.a_.expression_scope_.set(self.expression_scope_);
        self.a_.naming_class_.set(self.naming_class_);
        self.a_.last_functions_.set(self.last_functions_);
        self.a_.last_prefix_.set(self.last_prefix_);
        self.a_.declaration_class_.set(self.declaration_class_);
        self.a_.access_deferral_.set(self.access_deferral_);
        self.a_.base_object_.set(self.base_object_);
        self.a_.c_language_.set(self.c_language_);
        self.a_.linkage_extern_.set(self.linkage_extern_);
        self.a_.linkage_specified_.set(self.linkage_specified_);
        self.a_.pending_prototype_.set(self.pending_prototype_);
        self.a_.demanding_.set(self.demanding_);
        self.a_.current_epoch_.set(self.current_epoch_);
        self.a_.initializing_.set(self.initializing_);
        self.a_.unevaluated_.set(self.unevaluated_);
        self.a_.deferring_.set(self.deferring_);
        self.a_.deferring_reserved_.set(self.deferring_reserved_);
        self.a_.template_arguments_.set(self.template_arguments_);
        self.a_.callee_name_.set(self.callee_name_);
        self.a_.soft_substitution_.set(self.soft_substitution_);
        if !self.substitution_ || !self.a_.failed() {
            self.a_.failure_.set(self.failure_);
        }
        self.a_.direct_class_.set(self.direct_class_);
        self.a_.standard_only_.set(self.standard_only_);
        self.a_
            .explicit_specialization_
            .set(self.explicit_specialization_);
        self.a_.lexical_limit_.set(self.lexical_limit_);
        self.a_.names_.set_limit(self.limit_);
        self.a_.names_.set_dependent_uses(self.dependent_uses_);
        self.a_
            .names_
            .set_value_parameter_uses(self.value_parameter_uses_);
    }
}

use super::entity_records_h::ClassEntity;
use super::semantic_graph_h::{Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind};
use super::template_records_h::TemplateRole;
impl<'a> Analyzer<'a> {
    pub(super) fn templated_class(scope: Option<&Scope>) -> bool {
        let Some(scope) = scope else {
            return false;
        };
        if scope.kind != ScopeKind::Class {
            return false;
        }
        let Some(entity) = scope.entity.get_as::<ClassEntity>() else {
            return false;
        };
        let Some(facts) = entity.templ.get() else {
            return false;
        };
        let role = facts.role.get();
        role == TemplateRole::Template
            || role == TemplateRole::Pattern
            || role == TemplateRole::Partial
    }

    #[inline(never)]
    pub(super) fn dependent_type(&self, mut r#type: &Type) -> bool {
        let cached = r#type.dependence.get();
        if cached != 0 {
            return cached == 2;
        }
        let mut chain = r#type;
        let result;
        loop {
            let kind = r#type.kind;
            if (kind == TypeKind::Array || kind == TypeKind::Vector) && !r#type.owner.is_null() {
                result = true;
                r#type.dependence.set(2);
                break;
            }
            if matches!(
                kind,
                TypeKind::Pointer
                    | TypeKind::LValueReference
                    | TypeKind::RValueReference
                    | TypeKind::Array
                    | TypeKind::Vector
            ) {
                if let Some(element) = r#type.element.borrow() {
                    r#type = element;
                    let cached = r#type.dependence.get();
                    if cached != 0 {
                        result = cached == 2;
                        break;
                    }
                    continue;
                }
                result = false;
                break;
            }
            result = self.leaf_dependent(r#type);
            if kind == TypeKind::Function
                || kind == TypeKind::MemberPointer
                || kind == TypeKind::Pack
            {
                r#type.dependence.set(if result { 2 } else { 1 });
            }
            break;
        }
        while !ptr::eq(chain, r#type) {
            chain.dependence.set(if result { 2 } else { 1 });
            let Some(next) = chain.element.borrow() else {
                break;
            };
            chain = next;
        }
        result
    }

    pub(super) fn leaf_dependent(&self, r#type: &Type) -> bool {
        match r#type.kind {
            TypeKind::TemplateParameter => {
                r#type.unqualified.ptr() != self.auto_placeholder()
                    && r#type.unqualified.ptr() != self.decltype_auto_placeholder()
            }
            TypeKind::TemplateTemplateParameter => true,
            TypeKind::Class => {
                let Some(cls) = r#type.class_entity() else {
                    return false;
                };
                if let Some(facts) = cls.templ.get() {
                    let role = facts.role.get();
                    return role == TemplateRole::Template
                        || role == TemplateRole::Pattern
                        || role == TemplateRole::Partial
                        || facts.dependent.get();
                }
                let owner = cls.base.owner.get();
                owner.is_some() && Self::templated_class(owner)
            }
            TypeKind::Enum => {
                let owner = r#type.entity.get().and_then(|e| e.owner.get());
                owner.is_some() && Self::templated_class(owner)
            }
            TypeKind::MemberPointer => {
                r#type
                    .owner
                    .borrow()
                    .is_some_and(|owner| self.dependent_type(owner))
                    || r#type
                        .element
                        .borrow()
                        .is_some_and(|element| self.dependent_type(element))
            }
            TypeKind::Function => {
                if let Some(owner) = r#type.owner.borrow()
                    && self.dependent_type(owner)
                {
                    return true;
                }
                for &param in r#type.param_list() {
                    if self.dependent_type(param) {
                        return true;
                    }
                }
                r#type
                    .element
                    .borrow()
                    .is_some_and(|element| self.dependent_type(element))
            }
            TypeKind::Pack => {
                for &param in r#type.param_list() {
                    if self.dependent_type(param) {
                        return true;
                    }
                }
                false
            }
            TypeKind::Expansion | TypeKind::BoundPack => true,
            _ => false,
        }
    }
}

use super::analyzer_h::AnalyzerFailure;
use super::semantic_graph_h::Binding;
use super::template_records_h::TypeList;

/// Safe graph queries for structural template-parameter objects.
pub(super) mod parameter_object_queries {
    use super::super::analysis_records_h::BodyContext;
    use super::super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
    use super::super::ast_expressions_h::Expr;
    use super::super::ast_types_h::{Initializer, InitializerKind};
    use super::super::constant_interpreter_cpp::InitializerView;
    use super::super::constant_interpreter_h::ConstantInterpreter;
    use super::super::constant_values_h::{ConstValue, HeldAsConstant, ValueKind};
    use super::super::declaration_records_h::NamePrefix;
    use super::super::entity_records_h::{
        BaseClass, ClassEntity, ConstantState, DataMember, Entity, EntityKind,
        TemplateParameterEntity, VariableEntity,
    };
    use super::super::expression_facts_h::{ValueCategory, kImplicit};
    use super::super::function_records_h::FunctionEntity;
    use super::super::identifier_table_h::Identifier;
    use super::super::instantiation_context_h::ScratchContext;
    use super::super::pointer_map_h::PointerMap;
    use super::super::semantic_graph_h::{Binding, BindingKind, Scope};
    use super::super::semantic_types_h::{DeducedClassParameter, Type, kConst};
    use super::super::small_list_h::SmallList;
    use super::super::template_parameter_objects_cpp as policy;
    use super::super::token_kind_h::TokenKind;
    use crate::compat::arena_h::ArenaNode;
    use crate::compat::derived::GraphRef;
    use crate::compat::node::Must as _;
    use crate::compat::node::{DraftVal, Node, OptChild};
    use crate::compat::{BadAlloc, cpp_try, long_double::LongDouble};
    use std::ptr;

    #[derive(Clone, Copy)]
    pub(in super::super) struct Ty<'s>(&'s Type);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Constant<'s>(&'s ConstValue);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Expression<'s>(Node<'s, Expr>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Lexical<'s>(ArenaNode<'s, Scope>);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Class<'s>(&'s ClassEntity);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Base<'s>(&'s BaseClass);
    #[derive(Clone, Copy)]
    pub(in super::super) struct Member<'s>(&'s DataMember);
    #[derive(Clone, Copy)]
    pub(in super::super) struct MemberVariable<'s>(GraphRef<'s, Entity>);

    impl<'s> Ty<'s> {
        pub(in super::super) fn record(self) -> &'s Type {
            self.0
        }

        pub(in super::super) fn canonical(self) -> Self {
            Self(self.0.unqualified_type().canonical_type())
        }

        pub(in super::super) fn class(self) -> Option<Class<'s>> {
            self.0.unqualified_type().class_entity().map(Class)
        }

        pub(in super::super) fn array_element(self) -> Option<Self> {
            self.0.array_element().map(Self)
        }
    }

    impl<'s> Class<'s> {
        pub(in super::super) fn key(self) -> TokenKind {
            self.0.key.get()
        }

        pub(in super::super) fn bases(self) -> Option<Base<'s>> {
            self.0.bases.get().map(Base)
        }

        pub(in super::super) fn members(self) -> Option<Member<'s>> {
            self.0.members.get().map(Member)
        }

        pub(in super::super) fn base_count(self) -> u32 {
            self.0.base_count.get()
        }
    }

    impl<'s> Base<'s> {
        pub(in super::super) fn access(self) -> super::super::semantic_types_h::Access {
            self.0.access.get()
        }

        pub(in super::super) fn base_type(self) -> Ty<'s> {
            Ty(self.0.class().base.r#type.get().must())
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            self.0.next.get().map(Self)
        }
    }

    impl<'s> Member<'s> {
        pub(in super::super) fn access(self) -> super::super::semantic_types_h::Access {
            self.0.access.get()
        }

        pub(in super::super) fn bit_field(self) -> bool {
            self.0.bit_field.get()
        }

        pub(in super::super) fn variable(self) -> MemberVariable<'s> {
            MemberVariable(self.0.variable.handle().must())
        }

        pub(in super::super) fn next(self) -> Option<Self> {
            self.0.next.get().map(Self)
        }
    }

    impl<'s> MemberVariable<'s> {
        pub(in super::super) fn kind(self) -> EntityKind {
            self.0.kind()
        }

        pub(in super::super) fn name_is_null(self) -> bool {
            self.0.name.is_null()
        }

        pub(in super::super) fn is_mutable(self) -> bool {
            assert!(self.kind() == EntityKind::Variable);
            self.0.cast::<VariableEntity>().is_mutable.get()
        }

        pub(in super::super) fn value_type(self) -> Ty<'s> {
            Ty(self.0.get().r#type.get().must())
        }
    }

    impl Expression<'_> {
        pub(in super::super) fn location(self) -> u32 {
            self.0.location
        }
    }

    impl<'s> Constant<'s> {
        pub(in super::super) fn record(self) -> &'s ConstValue {
            self.0
        }

        pub(in super::super) fn value_type(self) -> Ty<'s> {
            Ty(self.0.r#type().must())
        }

        pub(in super::super) fn constant_bits(self) -> Option<u64> {
            if self.0.kind() != ValueKind::Integer {
                return None;
            }
            HeldAsConstant(self.0).then(|| self.0.bits())
        }

        pub(in super::super) fn floating(self) -> LongDouble {
            assert!(self.0.kind() == ValueKind::Floating);
            self.0.floating().value
        }

        pub(in super::super) fn element(self, index: u32) -> Self {
            assert!(matches!(self.0.kind(), ValueKind::Array | ValueKind::Class));
            let elements = self.0.published_elements().must();
            Self(&elements[index as usize])
        }

        pub(in super::super) fn active_union_element(self, class: Class<'s>) -> Option<Self> {
            assert!(matches!(self.0.kind(), ValueKind::Array | ValueKind::Class));
            assert!(class.key() == TokenKind::KW_UNION);
            assert!(
                self.value_type()
                    .canonical()
                    .class()
                    .is_some_and(|c| ptr::eq(c.0, class.0))
            );
            if self.0.extra() == 0 {
                return None;
            }
            let elements = self.0.published_elements().must();
            Some(Self(&elements[(self.0.extra() - 1) as usize]))
        }
    }

    pub(in super::super) struct Types<'s> {
        values: SmallList<&'s Type, 4>,
    }
    impl<'s> Types<'s> {
        pub(in super::super) fn new() -> Self {
            Self {
                values: SmallList::new(),
            }
        }
        pub(in super::super) fn push(&mut self, ty: Ty<'s>) -> Result<(), BadAlloc> {
            self.values.push(ty.0)
        }
        pub(in super::super) fn last(&self) -> Option<Ty<'s>> {
            self.values.as_slice().last().copied().map(Ty)
        }
        pub(in super::super) fn pop(&mut self) {
            let len = self.values.len();
            self.values.truncate(len - 1);
        }
    }

    pub(in super::super) struct Seed<'s> {
        syntax: DraftVal<'s, Initializer>,
        expression: Node<'s, Expr>,
        location: u32,
    }
    pub(in super::super) struct Source<'s> {
        r#type: Option<&'s Type>,
        constructor: Option<&'s FunctionEntity>,
    }

    pub(in super::super) struct Objects<'s, 'b> {
        analyzer: &'b Analyzer<'s>,
    }

    impl<'s, 'b> Objects<'s, 'b> {
        pub(in super::super) fn structural_class(
            &self,
            ty: Ty<'s>,
        ) -> Result<Option<Class<'s>>, AnalyzerFailure> {
            let Some(class) = ty.0.unqualified_type().class_entity() else {
                return Ok(None);
            };
            if !cpp_try!(self.analyzer.literal_type(ty.0)) {
                return Ok(None);
            }
            Ok(Some(Class(class)))
        }

        pub(in super::super) fn encode_scalar(
            &self,
            ty: Ty<'s>,
            bits: u64,
        ) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
            Ok(Some(Ty(cpp_try!(self.analyzer.types_.value(ty.0, bits)))))
        }

        pub(in super::super) fn encode_address(
            &self,
            value: Constant<'s>,
        ) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
            assert!(matches!(
                value.0.kind(),
                ValueKind::Pointer | ValueKind::MemberPointer
            ));
            Ok(cpp_try!(self.analyzer.structural_address(value.0)).map(Ty))
        }

        pub(in super::super) fn encode_aggregate(
            &self,
            ty: Ty<'s>,
            values: &Types<'s>,
            active: u32,
        ) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
            Ok(Some(Ty(cpp_try!(self.analyzer.types_.aggregate_value(
                ty.0,
                values.values.as_slice(),
                active,
            )))))
        }

        pub(in super::super) fn initializer(
            &self,
            expression: Expression<'s>,
            location: u32,
        ) -> Seed<'s> {
            let mut syntax = DraftVal::<Initializer>::zeroed();
            syntax.set(|i| &i.kind, InitializerKind::Assign);
            syntax.set_child(|i| &i.expression, Some(expression.0));
            syntax.set(|i| &i.location, location);
            Seed {
                syntax,
                expression: expression.0,
                location,
            }
        }

        pub(in super::super) fn source_type(&self, expression: Expression<'s>) -> Option<Ty<'s>> {
            let facts = expression.0.get().facts.get().must();
            let ty = facts.r#type.get().must();
            Some(Ty(ty.unqualified_type()))
        }

        pub(in super::super) fn deduce(
            &self,
            target: Ty<'s>,
            expression: Expression<'s>,
            scope: Lexical<'s>,
            location: u32,
        ) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
            assert!(DeducedClassParameter(target.record()));
            let templ = target.0.entity.get_as::<ClassEntity>().must();
            Ok(cpp_try!(self.analyzer.deduce_class_type(
                templ,
                &[Some(expression.0)],
                scope.0,
                location,
                true,
                None,
            ))
            .map(Ty))
        }

        pub(in super::super) fn new_source(&self) -> Source<'s> {
            Source {
                r#type: None,
                constructor: None,
            }
        }

        pub(in super::super) fn initialize_source(
            &self,
            source: &mut Source<'s>,
            target: Ty<'s>,
            initializer: &mut Seed<'s>,
            scope: Lexical<'s>,
            location: u32,
        ) -> Result<(), AnalyzerFailure> {
            assert!(source.r#type.is_none());
            let ty = cpp_try!(self.analyzer.types_.qualified(target.0, kConst));
            source.r#type = Some(ty);
            source.constructor = cpp_try!(self.analyzer.initialize_object_view(
                ty,
                initializer.syntax.as_view(),
                scope.0,
                location,
            ))
            .map(ArenaNode::as_ref);
            Ok(())
        }

        pub(in super::super) fn evaluate(
            &self,
            source: &Source<'s>,
            initializer: &Seed<'s>,
        ) -> Result<Option<Constant<'s>>, AnalyzerFailure> {
            let mut value = None;
            let ty = source.r#type.must();
            let mut interpreter = cpp_try!(ConstantInterpreter::new(self.analyzer));
            if !cpp_try!(interpreter.initialize_scratch(
                ty,
                source.constructor,
                true,
                Some(InitializerView::Assign(
                    initializer.expression,
                    initializer.location,
                )),
                &mut value,
            )) {
                return Ok(None);
            }
            Ok(value.map(Constant))
        }

        pub(in super::super) fn failed(&self) -> bool {
            self.analyzer.failed()
        }

        pub(in super::super) fn reject(&self, location: u32) -> Result<bool, AnalyzerFailure> {
            Analyzer::substitution_error(
                self.analyzer,
                location,
                Message::new(c"a class template argument must be a structural constant expression"),
                false,
            )
        }

        pub(in super::super) fn cached(&self, argument: Ty<'s>) -> bool {
            self.analyzer
                .parameter_object_index_
                .find(ptr::from_ref(argument.0).cast())
                != PointerMap::kMissing
        }

        pub(in super::super) fn parent(&self, scope: Lexical<'s>) -> Option<Lexical<'s>> {
            scope.0.get_same_link(|s| &s.parent).map(Lexical)
        }

        pub(in super::super) fn publish(
            &self,
            argument: Ty<'s>,
            source: &Source<'s>,
            value: Constant<'s>,
            scope: Lexical<'s>,
        ) -> Result<(), AnalyzerFailure> {
            let variable = cpp_try!(crate::entity_records_h::alloc_template_parameter_object_in(
                self.analyzer.arena_,
                Some(argument.0),
            ));
            variable.set_same_link(|v| &v.base.owner, Some(scope.0));
            variable.set_link_ref(|v| &v.base.r#type, source.r#type);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.analyzer
                    .graph_
                    .entities
                    .set(self.analyzer.graph_.entities.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.analyzer
                    .graph_
                    .entities
                    .update(|mut counter| *counter.pre_increment());
            }
            let var_ref = variable.as_ref();
            var_ref.defined.set(true);
            var_ref.is_constexpr.set(true);
            var_ref.is_inline().set(true);
            var_ref.constant.set(ConstantState::Object);
            cpp_try!(self.analyzer.set_evaluated(var_ref, value.0));
            cpp_try!(self.analyzer.parameter_object_index_.set(
                ptr::from_ref(argument.0).cast(),
                self.analyzer.parameter_objects_.len() as u32,
            ));
            cpp_try!(self.analyzer.parameter_objects_.push(variable));
            Ok(())
        }

        pub(in super::super) fn object_use(
            &self,
            argument: Ty<'s>,
            location: u32,
        ) -> Result<Expression<'s>, AnalyzerFailure> {
            let row = argument.0.entity.handle().must();
            let node = cpp_try!(
                self.analyzer
                    .implicit_id_expr(row.get().name.borrow(), location)
            );
            let facts = cpp_try!(self.analyzer.new_facts_node(
                node.upcast(),
                row.get().r#type.get(),
                ValueCategory::LValue,
            ));
            facts.set_link_graph(|f| &f.entity, Some(row));
            facts.as_ref().set_flags(kImplicit);
            Ok(Expression(node.upcast()))
        }
    }

    pub(in super::super) struct Restore<'s, 'b> {
        analyzer: &'b Analyzer<'s>,
        expression_scope: Option<ArenaNode<'s, Scope>>,
        prefix: NamePrefix<'s>,
    }
    impl Restore<'_, '_> {
        pub(in super::super) fn restore(self) {
            self.analyzer.expression_scope_.set(self.expression_scope);
            self.analyzer.last_prefix_.set(self.prefix);
        }
    }

    impl<'a> Analyzer<'a> {
        pub(in super::super) fn structural_class_type(
            &self,
            ty: &'a Type,
        ) -> Result<bool, AnalyzerFailure> {
            let graph = Objects { analyzer: self };
            policy::structural_class_type(&graph, Ty(ty))
        }

        #[inline(never)]
        pub(in super::super) fn class_template_argument(
            &self,
            expr: Node<'a, Expr>,
            scope: ArenaNode<'a, Scope>,
            target: Option<&'a Type>,
        ) -> Result<Option<&'a Type>, AnalyzerFailure> {
            let _scratch = cpp_try!(ScratchContext::new(self));
            let saved_expression_scope = self.expression_scope_.get();
            let saved_prefix = self.last_prefix_.get();
            self.with_body_context_if_null(BodyContext::zeroed, || {
                let graph = Objects { analyzer: self };
                let restore = Restore {
                    analyzer: self,
                    expression_scope: saved_expression_scope,
                    prefix: saved_prefix,
                };
                Ok(cpp_try!(policy::class_template_argument(
                    &graph,
                    restore,
                    Expression(expr),
                    Lexical(scope),
                    target.map(Ty),
                ))
                .map(|ty| ty.0))
            })
        }

        pub(in super::super) fn template_argument_object_use(
            &self,
            argument: &'a Type,
            location: u32,
        ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
            let graph = Objects { analyzer: self };
            Ok(cpp_try!(policy::template_argument_object_use(
                &graph,
                Ty(argument),
                location,
            ))
            .0)
        }

        pub(in super::super) fn parameter_object_binding(
            &self,
            parameter: &'a TemplateParameterEntity,
            argument: &'a Type,
            _scope: &'a Scope,
            name: Option<&'a Identifier>,
        ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
            let index = self
                .parameter_object_index_
                .find(ptr::from_ref(argument).cast());
            let object = self.parameter_objects_.at(index as usize);
            let binding = cpp_try!(self.new_binding_node(
                BindingKind::Variable,
                name,
                Some(object.upcast()),
                object.as_ref().base.r#type.get(),
            ));
            let ty = parameter.value_type.get().must();
            Binding::set_dependent(
                binding.as_ref(),
                self.dependent_type(ty) || DeducedClassParameter(ty),
            );
            Binding::set_value_dependent(binding.as_ref(), true);
            Ok(binding)
        }
    }
}

#[path = "class_templates/substitution.rs"]
mod substitution;
pub(super) use substitution::{DeclaratorName, NameDeclared};
#[path = "class_templates/argument_matching.rs"]
mod argument_matching;
#[path = "class_templates/instantiation.rs"]
mod instantiation;
pub use instantiation::{HasDefault, IsDependentMember};
