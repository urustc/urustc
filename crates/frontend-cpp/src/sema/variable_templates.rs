//! Translation of dev/src/sema/variable_templates.cpp.
//! Variable-template declarations, canonical specialization cache and definitions.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_keys_h::SpecializationKey;
use super::ast_clone_h::{CloneFailureKind, SyntaxCloner};
use super::ast_expressions_h::ExprKind;
use super::ast_names_h::{Name, NameComponent};
use super::ast_types_h::{Initializer, InitializerKind};
use super::declaration_records_h::{DeclaratorInfo, Specifiers};
use super::entity_records_h::{
    ClassEntity, Entity, EntityKind, FactState, TemplateParameterEntity, VariableEntity,
};
use super::instantiation_context_h::InstantiationContext;
use super::lookup_h::{LookupFilter, NameLookup};
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::{Type, TypeKind, kConst};
use super::small_list_h::SmallList;
use super::template_packs_h::FrameExpander;
use super::template_records_h::TypeList;
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::node::Must as _;
use crate::compat::node::RefNode;
use crate::compat::reentrant::Slot;
use std::ptr;

struct SwapTemplateEntities<'s, 'a> {
    slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>,
    entities: Vec<ArenaNode<'a, TemplateParameterEntity>>,
}

impl<'s, 'a> SwapTemplateEntities<'s, 'a> {
    fn new(slot: &'s Slot<Vec<ArenaNode<'a, TemplateParameterEntity>>>) -> Self {
        let mut entities = Vec::new();
        slot.swap(&mut entities);
        Self { slot, entities }
    }
}

impl Drop for SwapTemplateEntities<'_, '_> {
    fn drop(&mut self) {
        self.slot.swap(&mut self.entities);
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn variable_template_of(binding: Option<&Binding>) -> Option<&VariableEntity> {
        let binding = binding?;
        if binding.kind != BindingKind::Variable {
            return None;
        }
        let variable = binding.entity.get_as::<VariableEntity>()?;
        if variable
            .templ
            .get()
            .is_some_and(|facts| !facts.head.is_null())
        {
            Some(variable)
        } else {
            None
        }
    }

    pub(super) fn declare_variable_template(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        lookup: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let facts = crate::compat::cpp_try!(self.variable_template_facts(variable));
        if let Some(head) = facts.as_ref().head.get() {
            let template_list = self.template_list_.get().must();
            let template_scope = self.template_scope_.get().must();
            crate::compat::cpp_try!(self.merge_template_head(
                head,
                template_list.get(),
                template_scope,
                location,
            ));
        } else {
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
            facts.set_same_link(|f| &f.head, Some(head));
        }
        if initializer.is_some() || facts.parameters.is_null() {
            facts.set_link_ref_node(|f| &f.initializer, initializer);
            facts.set_same_link(|f| &f.parameters, Some(scope));
            facts.set_same_link(|f| &f.scope, Some(lookup));
            facts.location().set(location);
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn named_variable_template(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let found =
            crate::compat::cpp_try!(self.lookup_bare_name(name, scope, LookupFilter::Ordinary));
        let templ = found.binding.and_then(|binding| {
            let variable = binding
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<VariableEntity>)?;
            variable
                .as_ref()
                .templ
                .get()
                .is_some_and(|t| !t.head.is_null())
                .then_some(variable)
        });
        let Some(templ) = templ else {
            return Err(Self::error(
                self,
                name.location,
                Message::new(c"a template-id declarator of no variable template"),
            ));
        };
        Ok(Some(templ))
    }

    pub(super) fn variable_template_binding(
        &self,
        found: ArenaNode<'a, Binding>,
        component: &'a NameComponent,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<ArenaNode<'a, Binding>>, AnalyzerFailure> {
        let Some(templ_node) = found
            .get_same_link(|b| &b.entity)
            .and_then(ArenaNode::downcast::<VariableEntity>)
            .filter(|v| v.as_ref().templ.get().is_some_and(|t| !t.head.is_null()))
        else {
            return Ok(None);
        };
        let head = templ_node
            .get_same_link(|v| &v.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let mut arguments = TypeList::new();
        if !crate::compat::cpp_try!(self.template_arguments(
            component,
            scope,
            &mut arguments,
            Some(head.as_ref()),
            None,
        )) {
            return Ok(None);
        }
        crate::compat::cpp_try!(self.default_template_arguments(
            head,
            &mut arguments,
            component.location,
            None,
        ));
        if self.failed() {
            return Ok(None);
        }
        let Some(variable) = crate::compat::cpp_try!(self.variable_specialization(
            templ_node,
            &arguments,
            component.location,
            false,
        )) else {
            return Ok(None);
        };
        let binding = variable
            .get_same_link(|v| &v.templ)
            .must()
            .get_same_link(|t| &t.binding)
            .must();
        if found.declared_in.get().map(ptr::from_ref)
            == binding.declared_in.get().map(ptr::from_ref)
        {
            binding.access.set(found.access.get());
        }
        Ok(Some(binding))
    }

    pub(super) fn variable_specialization(
        &self,
        templ_node: ArenaNode<'a, VariableEntity>,
        given: &TypeList<'a>,
        location: u32,
        declared: bool,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let templ = templ_node.as_ref();
        let templ_facts = templ.templ.get().must();
        let head = templ_facts.head.get().must();
        let mut arguments = TypeList::new();
        if !crate::compat::cpp_try!(self.match_template_arguments(
            head,
            given.as_slice(),
            &mut arguments,
            self.soft_substitution_.get() == 0,
            location,
            false,
        )) {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"variable template arguments do not match their parameters"),
                false,
            ));
            return Ok(None);
        }
        if self.cxx20_.get()
            && !crate::compat::cpp_try!(self.template_constraints_satisfied(
                Some(head),
                &arguments,
                location,
            ))
        {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"variable template constraints are not satisfied"),
                false,
            ));
            return Ok(None);
        }
        let probe = SpecializationKey {
            primary: ptr::from_ref(templ).cast(),
            arguments: KeySlice::from_slice(arguments.as_slice()),
        };
        if let Some(found) = self.specializations_.find_by(&probe) {
            if found.r#type.is_null() && !declared {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(
                        c"an auto variable template's specialization named in its own initializer",
                    ),
                ));
            }
            return Ok(Some(found.cast::<VariableEntity>()));
        }
        let mut known = !declared;
        for &arg in arguments.as_slice() {
            known = known && !arg.is_some_and(|ty| self.dependent_type(ty));
        }
        let mut deduced = TypeList::new();
        let partial = if known
            && (!templ_facts.partials.is_null() || templ_facts.partial_positions.get() != 0)
        {
            crate::compat::cpp_try!(self.matched_partial(
                templ_node,
                arguments.as_slice(),
                &mut deduced,
                location,
            ))
        } else {
            None
        };
        let source = partial.map_or(templ, ArenaNode::as_ref);
        let automatic = known && !source.templ.get().must().auto_type.is_null();
        let ty = if declared || automatic {
            None
        } else if let Some(partial) = partial {
            let partial_ref = partial.as_ref();
            crate::compat::cpp_try!(self.substitute(
                partial_ref.base.r#type.get(),
                &Self::substitution_of(
                    partial_ref.templ.get().must().head.get().must(),
                    deduced.as_slice(),
                ),
            ))
        } else {
            crate::compat::cpp_try!(self.substitute(
                templ.base.r#type.get(),
                &Self::substitution_of(head, arguments.as_slice()),
            ))
        };
        if ty.is_none() && !declared && !automatic {
            crate::compat::cpp_try!(Self::substitution_error(
                self,
                location,
                Message::new(c"substitution failed in the variable template's type"),
                false,
            ));
            return Ok(None);
        }
        let variable = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            templ.base.name.borrow(),
            templ_node.get_same_link(|v| &v.base.owner),
            ty,
        ));
        variable.is_static.set(templ.is_static.get());
        variable.is_constexpr.set(source.is_constexpr.get());
        variable.is_constinit().set(source.is_constinit().get());
        variable
            .is_thread_local()
            .set(templ.is_thread_local().get());
        variable.internal_linkage.set(templ.internal_linkage.get());
        let facts = crate::compat::cpp_try!(self.variable_template_facts(variable));
        facts.set_same_link(|f| &f.pattern, Some(templ_node));
        let stored = crate::compat::cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
        facts.set_nullable_array(|f| &f.argument_record, Some(stored));
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Variable,
            templ.base.name.borrow(),
            Some(variable.upcast::<Entity>()),
            ty,
        ));
        Binding::set_hidden(binding.as_ref(), true);
        variable.copy_same_link(|v| &v.base.owner, binding, |b| &b.declared_in);
        facts.set_same_link(|f| &f.binding, Some(binding));
        let key = SpecializationKey {
            primary: ptr::from_ref(templ).cast(),
            arguments: KeySlice::from_slice(stored),
        };
        crate::compat::cpp_try!(
            self.specializations_
                .insert(&key, &variable.upcast::<Entity>())
        );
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
        if automatic
            && (!crate::compat::cpp_try!(self.instantiate_variable_specialization(variable))
                || variable.base.r#type.is_null())
        {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"an auto variable template's specialization without an initializer to deduce from",
                ),
            ));
        }
        Ok(Some(variable))
    }

    pub(super) fn matched_partial(
        &self,
        templ_node: ArenaNode<'a, VariableEntity>,
        arguments: &[Option<&'a Type>],
        deduced: &mut TypeList<'a>,
        location: u32,
    ) -> Result<Option<ArenaNode<'a, VariableEntity>>, AnalyzerFailure> {
        let templ = templ_node.as_ref();
        let source_node = templ_node.get_same_link(|v| &v.templ).must();
        let source = source_node.as_ref();
        let mut best: Option<ArenaNode<'a, VariableEntity>> = None;
        let mut matches = SmallList::<ArenaNode<'a, VariableEntity>, 4>::new();
        let mut consider =
            |mut partial: Option<ArenaNode<'a, VariableEntity>>| -> Result<(), AnalyzerFailure> {
                while let Some(current) = partial {
                    let mut trial = TypeList::new();
                    let candidate_node = current.get_same_link(|v| &v.templ).must();
                    let candidate = candidate_node.as_ref();
                    if !crate::compat::cpp_try!(self.deduce_partial_arguments(
                        candidate.head.get().must(),
                        candidate.argument_types().unwrap_or(&[]),
                        arguments,
                        &mut trial,
                    )) {
                        partial = candidate_node.get_same_link(|c| &c.next_partial);
                        continue;
                    }
                    if self.cxx20_.get()
                        && !crate::compat::cpp_try!(self.template_constraints_satisfied(
                            candidate.head.get(),
                            &trial,
                            location,
                        ))
                    {
                        partial = candidate_node.get_same_link(|c| &c.next_partial);
                        continue;
                    }
                    crate::compat::cpp_try!(matches.push(current));
                    if match best {
                        None => true,
                        Some(best_var) => {
                            crate::compat::cpp_try!(
                                self.variable_partial_ordered(current.as_ref(), best_var.as_ref())
                            ) && !crate::compat::cpp_try!(
                                self.variable_partial_ordered(best_var.as_ref(), current.as_ref())
                            )
                        }
                    } {
                        best = Some(current);
                        crate::compat::cpp_try!(deduced.try_clone_from(&trial));
                    }
                    partial = candidate_node.get_same_link(|c| &c.next_partial);
                }
                Ok(())
            };
        consider(source_node.get_same_link(|s| &s.partials))?;
        let mut lists = SmallList::<ArenaNode<'a, Entity>, 4>::new();
        crate::compat::cpp_try!(self.indexed_partials(
            &templ.base,
            source.partial_positions.get(),
            arguments,
            &mut lists,
        ));
        for &head in lists.as_slice() {
            consider(head.downcast::<VariableEntity>())?;
        }
        if let Some(best_var) = best {
            for &other in matches.as_slice() {
                if other != best_var
                    && (!crate::compat::cpp_try!(
                        self.variable_partial_ordered(best_var.as_ref(), other.as_ref())
                    ) || crate::compat::cpp_try!(
                        self.variable_partial_ordered(other.as_ref(), best_var.as_ref())
                    ))
                {
                    return Err(Self::error(
                        self,
                        location,
                        Message::new(
                            c"a specialization matches several partial specializations, none more specialized",
                        ),
                    ));
                }
            }
        }
        Ok(best)
    }

    pub(super) fn auto_variable_type(
        &self,
        variable_node: ArenaNode<'a, VariableEntity>,
        specifiers: &Specifiers<'a>,
        declared: &'a Type,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<Option<&'a Type>, AnalyzerFailure> {
        let variable = variable_node.as_ref();
        let saved_auto = self.auto_deduced_.get();
        self.auto_deduced_.set(None);
        let mut ty = crate::compat::cpp_try!(self.deduced_type(
            specifiers,
            declared,
            initializer,
            None,
            scope,
            location,
            false,
        ));
        self.auto_deduced_.set(saved_auto);
        if let Some(deduced) = ty
            && (specifiers.is_constexpr || variable.is_constexpr.get())
        {
            ty = Some(crate::compat::cpp_try!(
                self.types_.qualified(deduced, kConst)
            ));
        }
        if let Some(deduced) = ty {
            variable_node
                .get_same_link(|v| &v.templ)
                .must()
                .get_same_link(|t| &t.binding)
                .must()
                .set_link_ref(|b| &b.r#type, Some(deduced));
        }
        Ok(ty)
    }

    #[inline(never)]
    pub(super) fn variable_partial_specialization(
        &self,
        specifiers: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let name = info.name.must().get();
        let templ_node = crate::compat::cpp_try!(self.named_variable_template(name, scope)).must();
        let templ = templ_node.as_ref();
        let source = templ_node.get_same_link(|v| &v.templ).must();
        let head = source.get_same_link(|t| &t.head).must();
        let mut given = TypeList::new();
        crate::compat::cpp_try!(self.template_arguments(
            name.last_component(),
            scope,
            &mut given,
            Some(head.as_ref()),
            None,
        ));
        crate::compat::cpp_try!(self.default_template_arguments(head, &mut given, location, None));
        let mut arguments = TypeList::new();
        crate::compat::cpp_try!(self.match_template_arguments(
            head.as_ref(),
            given.as_slice(),
            &mut arguments,
            true,
            location,
            false,
        ));
        let ty = if specifiers.is_constexpr {
            Some(crate::compat::cpp_try!(
                self.types_.qualified(info.r#type.must(), kConst)
            ))
        } else {
            info.r#type
        };
        let partial = crate::compat::cpp_try!(self.new_entity_node::<VariableEntity>(
            EntityKind::Variable,
            templ.base.name.borrow(),
            templ_node.get_same_link(|v| &v.base.owner),
            ty,
        ));
        partial.defined.set(initializer.is_some());
        partial.is_constexpr.set(specifiers.is_constexpr);
        partial.is_constinit().set(specifiers.is_constinit);
        let facts = crate::compat::cpp_try!(self.variable_template_facts(partial));
        let template_list = self.template_list_.get().must();
        let template_scope = self.template_scope_.get().must();
        let partial_head = {
            let entities = SwapTemplateEntities::new(&self.template_entities_);
            crate::compat::cpp_try!(self.template_head(
                template_list.get(),
                template_scope,
                &entities.entities,
            ))
        };
        facts.set_same_link(|f| &f.head, Some(partial_head));
        crate::compat::cpp_try!(self.check_partial_arguments(
            head.as_ref(),
            partial_head.as_ref(),
            arguments.as_slice(),
            location,
        ));
        let stored = crate::compat::cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
        facts.set_nullable_array(|f| &f.argument_record, Some(stored));
        facts.set_link_ref_node(|f| &f.initializer, initializer);
        facts.set_same_link(|f| &f.parameters, Some(scope));
        facts.set_same_link(|f| &f.scope, Some(scope));
        facts.location().set(location);
        if self.holds_auto(info.r#type) {
            facts.set_link_ref(|f| &f.auto_type, info.r#type);
            facts.auto_cv.set(specifiers.cv);
            crate::compat::cpp_try!(self.note_placeholder_constraint(
                ptr::from_ref(facts.as_ref()).cast(),
                specifiers.type_specifier,
            ));
        }
        let index_key = self.partial_index_key(
            head.as_ref(),
            facts.as_ref().argument_types().unwrap_or(&[]),
        );
        let former = crate::compat::cpp_try!(self.index_partial(
            &templ.base,
            partial.upcast::<Entity>(),
            index_key,
            source.get_same_link(|s| &s.partials).map(ArenaNode::upcast),
            &source.as_ref().partial_positions,
        ))
        .and_then(ArenaNode::downcast::<VariableEntity>);
        if index_key.is_some() {
            facts.set_same_link(|f| &f.next_partial, former);
        } else if let Some(former) = former {
            former
                .get_same_link(|v| &v.templ)
                .must()
                .set_same_link(|f| &f.next_partial, Some(partial));
        } else {
            source.set_same_link(|f| &f.partials, Some(partial));
        }
        if let Some(initializer) = initializer {
            crate::compat::cpp_try!(self.initializer_names(initializer, scope, false));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn variable_explicit_specialization(
        &self,
        specifiers: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        self.explicit_specialization_.set(false);
        let saved_class = self.declaration_class_.get();
        if let Some(qualifier) = info.qualifier
            && qualifier.kind == ScopeKind::Class
            && scope.kind == ScopeKind::Namespace
        {
            self.declaration_class_.set(Some(qualifier.as_ref()));
        }
        let name = info.name.must().get();
        let templ_node = crate::compat::cpp_try!(self.named_variable_template(name, scope)).must();
        let head = templ_node
            .get_same_link(|v| &v.templ)
            .must()
            .get_same_link(|t| &t.head)
            .must();
        let mut given = TypeList::new();
        crate::compat::cpp_try!(self.template_arguments(
            name.last_component(),
            scope,
            &mut given,
            Some(head.as_ref()),
            None,
        ));
        self.declaration_class_.set(saved_class);
        crate::compat::cpp_try!(self.default_template_arguments(head, &mut given, location, None));
        let Some(variable) = crate::compat::cpp_try!(
            self.variable_specialization(templ_node, &given, location, true)
        ) else {
            return Ok(());
        };
        let facts = variable.as_ref().templ.get().must();
        if variable.base.r#type.is_null() {
            variable.is_constexpr.set(specifiers.is_constexpr);
        }
        if variable.base.r#type.is_null() {
            variable.is_constinit().set(specifiers.is_constinit);
        }
        if variable.base.r#type.is_null() && self.holds_auto(info.r#type) {
            let deduced = crate::compat::cpp_try!(self.auto_variable_type(
                variable,
                specifiers,
                info.r#type.must(),
                initializer,
                scope,
                location,
            ));
            variable.set_link_ref(|v| &v.base.r#type, deduced);
        } else if variable.base.r#type.is_null() {
            let ty = if specifiers.is_constexpr {
                Some(crate::compat::cpp_try!(
                    self.types_.qualified(info.r#type.must(), kConst)
                ))
            } else {
                info.r#type
            };
            variable.set_link_ref(|v| &v.base.r#type, ty);
            variable
                .get_same_link(|v| &v.templ)
                .must()
                .get_same_link(|f| &f.binding)
                .must()
                .set_link_ref(|b| &b.r#type, ty);
        }
        let member = templ_node
            .as_ref()
            .base
            .owner
            .get()
            .is_some_and(|owner| owner.kind == ScopeKind::Class);
        let declared = member && facts.state.get() == FactState::Done && !variable.defined.get();
        if facts.state.get() != FactState::NotStarted && !declared {
            return Err(Self::error(
                self,
                location,
                Message::new(
                    c"an explicit specialization after the specialization's instantiation or definition",
                ),
            ));
        }
        if declared && initializer.is_none() {
            return Ok(());
        }
        let facts_in = variable.get_same_link(|v| &v.templ).must();
        facts.state.set(FactState::Done);
        facts_in.set_link_ref_node(|f| &f.initializer, initializer);
        facts_in.set_same_link(|f| &f.scope, Some(scope));
        facts.location().set(location);
        variable.defined.set(initializer.is_some() || !member);
        if initializer.is_some() && self.semantic() {
            self.expression_scope_.set(Some(scope));
            crate::compat::cpp_try!(self.initialize_specialization(
                variable,
                initializer,
                scope,
                location,
            ));
        }
        Ok(())
    }

    pub(super) fn initialize_specialization(
        &self,
        variable: ArenaNode<'a, VariableEntity>,
        initializer: Option<RefNode<'a, Initializer>>,
        scope: ArenaNode<'a, Scope>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let variable_ref = variable.as_ref();
        let initializer_ref = initializer.map(RefNode::get);
        let mut ty = crate::compat::cpp_try!(self.complete_array_from_initializer(
            variable_ref.base.r#type.get().must(),
            initializer_ref,
            true,
        ));
        let init = initializer_ref.must();
        crate::compat::cpp_try!(self.initialize_variable(variable, ty, init, scope, location));
        if ty.kind == TypeKind::Array
            && ty.bound == 0
            && ty.owner.is_null()
            && (init.kind == InitializerKind::Assign || init.kind == InitializerKind::Braced)
            && let Some(expr) = init.expression.get()
            && expr.kind == ExprKind::BracedInit
            && let Some(facts) = expr.get().facts.get()
        {
            ty = facts.r#type.get().must();
        }
        if variable_ref
            .base
            .r#type
            .get()
            .is_none_or(|current| !ptr::eq(ty, current))
        {
            variable.set_link_ref(|v| &v.base.r#type, Some(ty));
            variable
                .get_same_link(|v| &v.templ)
                .must()
                .get_same_link(|t| &t.binding)
                .must()
                .set_link_ref(|b| &b.r#type, Some(ty));
        }
        self.record_constant_initializer(variable.as_in_arena(), initializer_ref, Some(scope))
    }

    pub(super) fn variable_partial_ordered(
        &self,
        first: &'a VariableEntity,
        second: &'a VariableEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let first_facts = first.templ.get().must();
        let second_facts = second.templ.get().must();
        self.partial_ordered(
            &first.base,
            first_facts.head.get().must(),
            first_facts.argument_types().unwrap_or(&[]),
            &second.base,
            second_facts.head.get().must(),
            second_facts.argument_types().unwrap_or(&[]),
        )
    }

    #[inline(always)]
    pub(super) fn instantiate_variable_specialization_ref(
        &self,
        variable: &'a VariableEntity,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = variable.templ.get().must();
        if facts.state.get() != FactState::NotStarted {
            return Ok(facts.state.get() == FactState::Done && variable.defined.get());
        }
        let stored_args = facts.argument_types().unwrap_or(&[]);
        for &arg in stored_args {
            if arg.is_some_and(|ty| self.dependent_type(ty)) {
                return Ok(false);
            }
        }
        let pattern = facts.pattern.get().must();
        let probe = SpecializationKey {
            primary: ptr::from_ref(pattern).cast(),
            arguments: KeySlice::from_slice(stored_args),
        };
        let variable_node = self
            .specializations_
            .find_by(&probe)
            .must()
            .cast::<VariableEntity>();
        self.instantiate_variable_specialization(variable_node)
    }

    #[inline(never)]
    pub(super) fn instantiate_variable_specialization(
        &self,
        variable_node: ArenaNode<'a, VariableEntity>,
    ) -> Result<bool, AnalyzerFailure> {
        let variable = variable_node.as_ref();
        let facts = variable_node.get_same_link(|v| &v.templ).must();
        if facts.state.get() != FactState::NotStarted {
            return Ok(facts.state.get() == FactState::Done && variable.defined.get());
        }
        let stored_args = facts.as_ref().argument_types().unwrap_or(&[]);
        for &arg in stored_args {
            if arg.is_some_and(|ty| self.dependent_type(ty)) {
                return Ok(false);
            }
        }
        let pattern_node = facts.get_same_link(|f| &f.pattern).must();
        let pattern = pattern_node.as_ref();
        let mut source_node = pattern_node.get_same_link(|v| &v.templ).must();
        let mut deduced = TypeList::new();
        let best = if !source_node.as_ref().partials.is_null()
            || source_node.as_ref().partial_positions.get() != 0
        {
            crate::compat::cpp_try!(self.matched_partial(
                pattern_node,
                stored_args,
                &mut deduced,
                facts.location().get(),
            ))
        } else {
            None
        };
        let arguments_slice: &[Option<&'a Type>] = if let Some(best_node) = best {
            source_node = best_node.get_same_link(|v| &v.templ).must();
            deduced.as_slice()
        } else {
            stored_args
        };
        let mut outside: Option<ArenaNode<'a, VariableEntity>> = None;
        if best.is_none() && source_node.as_ref().initializer.is_null() && !pattern.defined.get() {
            outside = crate::compat::cpp_try!(self.outside_pattern_variable(pattern));
            while let Some(out) = outside
                && !out.as_ref().defined.get()
            {
                outside = crate::compat::cpp_try!(self.outside_pattern_variable(out.as_ref()));
            }
            if let Some(out) = outside
                && let Some(out_facts) = out.get_same_link(|v| &v.templ)
                && !out_facts.as_ref().head.is_null()
            {
                source_node = out_facts;
            } else {
                outside = None;
            }
        }
        let source = source_node.as_ref();
        let definition = best.or(outside).map_or(pattern, ArenaNode::as_ref);
        if source.parameters.is_null()
            || (source.initializer.is_null() && !definition.defined.get())
        {
            return Ok(false);
        }
        facts.state.set(FactState::InProgress);
        let qualified = outside.is_none()
            && best.is_none()
            && pattern
                .base
                .owner
                .get()
                .is_some_and(|owner| owner.kind == ScopeKind::Class)
            && source
                .scope
                .get()
                .is_some_and(|s| source.parameters.get().is_none_or(|p| !ptr::eq(s, p)));
        let frame = if outside.is_some() {
            let owner = pattern_node.get_same_link(|v| &v.base.owner).must();
            let owner_cls = owner.as_ref().entity.get_as::<ClassEntity>().must();
            crate::compat::cpp_try!(self.outside_frames(
                source_node.get_same_link(|s| &s.parameters),
                arguments_slice,
                owner_cls,
                owner,
                source.scope.get(),
            ))
        } else if qualified {
            let owner = pattern_node.get_same_link(|v| &v.base.owner).must();
            crate::compat::cpp_try!(self.instantiation_frame(
                source_node.get_same_link(|s| &s.parameters).must(),
                arguments_slice,
                owner,
                source.scope.get(),
                None,
            ))
        } else {
            let params = source_node.get_same_link(|s| &s.parameters).must();
            let parent = params.get_same_link(|s| &s.parent).must();
            crate::compat::cpp_try!(self.instantiation_frame(
                params,
                arguments_slice,
                parent,
                None,
                None,
            ))
        };
        let mut expander = crate::compat::cpp_try!(FrameExpander::new(self, Some(frame.as_ref())));
        let packs = expander.get();
        let mut cloner =
            SyntaxCloner::<AnalyzerFailure>::new(self.arena_.as_discard_arena(), true, packs);
        let initializer = crate::compat::cpp_try!(
            cloner
                .initializer(source.initializer.get().map(RefNode::from_ref))
                .map_err(|e| match e.into_kind() {
                    CloneFailureKind::Allocation(e) => AnalyzerFailure::from(e),
                    CloneFailureKind::Expansion(e) => e,
                })
        );
        let depth = crate::compat::cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            source.location().get(),
        ));
        let completed = InstantiationContext::with(
            self,
            depth,
            false,
            NameLookup::kNoLimit,
            || -> Result<bool, AnalyzerFailure> {
                if variable.base.r#type.is_null() {
                    if let Some(auto_type) = source.auto_type.get()
                        && initializer.is_some()
                    {
                        let mut specs = Specifiers::zeroed();
                        specs.cv = source.auto_cv.get();
                        specs.is_static = true;
                        if !self.placeholder_constraints_.is_empty() {
                            specs.type_specifier =
                                self.placeholder_constraint(ptr::from_ref(source).cast());
                        }
                        let deduced = crate::compat::cpp_try!(self.auto_variable_type(
                            variable_node,
                            &specs,
                            auto_type,
                            initializer,
                            frame,
                            source.location().get(),
                        ));
                        variable_node.set_link_ref(|v| &v.base.r#type, deduced);
                    }
                    if variable.base.r#type.is_null() {
                        return Ok(false);
                    }
                }
                variable.defined.set(true);
                self.expression_scope_.set(Some(frame));
                if initializer.is_some() {
                    crate::compat::cpp_try!(self.initialize_specialization(
                        variable_node,
                        initializer,
                        frame,
                        source.location().get(),
                    ));
                } else {
                    crate::compat::cpp_try!(self.default_initialize(
                        variable,
                        variable.base.r#type.get().must(),
                        source.location().get(),
                    ));
                    if variable.is_constinit().get() {
                        crate::compat::cpp_try!(self.record_constant_initializer(
                            variable_node.as_in_arena(),
                            None,
                            Some(frame),
                        ));
                    }
                }
                crate::compat::cpp_try!(self.check_destruction(
                    variable.base.r#type.get().must(),
                    frame.as_ref(),
                    source.location().get(),
                ));
                Ok(true)
            },
        )?;
        if !completed {
            return Ok(false);
        }
        facts.set_link_ref_node(|f| &f.initializer, initializer);
        facts.set_same_link(|f| &f.scope, Some(frame));
        facts.location().set(source.location().get());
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
}
