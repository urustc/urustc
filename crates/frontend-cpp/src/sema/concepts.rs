//! Translation of dev/src/sema/concepts.cpp.
//! Publication and satisfaction retain arena identities. A map slot is read
//! once before subsequent queries can grow the map.
#![forbid(unsafe_code)]
use super::analysis_records_h::BodyContext;
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::analyzer_keys_h::SpecializationKey;
use super::ast_declarations_h::ConceptDecl;
use super::ast_expressions_h::IdExpr;
use super::ast_names_h::{Name, NameComponent};
use super::entity_records_h::{Entity, EntityKind, FactState, TemplateParameterEntity};
use super::expression_facts_h::{ExprFacts, ValueCategory, kFolded, kValueDependentUse};
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::{InstantiationContext, SoftSubstitution};
use super::lookup_h::{LookupFilter, NameLookup};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::semantic_types_h::Type;
use super::template_records_h::{
    ConceptEntity, ConceptEvaluation, ConstraintPredicate, ConstraintStatus, TemplateHead, TypeList,
};
use crate::compat::arena_h::{ArenaNode, KeySlice};
use crate::compat::cpp_try;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::reentrant::Slot;
use std::{cell::Cell, ptr};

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
    pub(super) fn placeholder_concept_status(
        &self,
        constrained: super::placeholder_constraints_cpp::ConstrainedAuto<'a>,
        deduced: &'a Type,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<ConstraintStatus, AnalyzerFailure> {
        let specifier = constrained.specifier();
        let name = specifier.get().name().must();
        let scope = scope.must();
        self.concept_constraint(name.get(), deduced, scope)
    }

    #[inline(never)]
    pub(super) fn concept_declaration(
        &self,
        decl: &'a ConceptDecl,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let location = decl.base_.location;
        let (Some(template_list), Some(template_scope)) =
            (self.template_list_.get(), self.template_scope_.get())
        else {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a concept definition requires a template parameter list"),
            ));
        };
        if !ptr::eq(scope.as_ref(), template_scope.as_ref())
            || template_list.get().parameters.is_empty()
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a concept definition requires a template parameter list"),
            ));
        }
        if self.current_template_constraint().is_some()
            || Self::HasTypeConstraints(template_list.get())
        {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a concept definition cannot have associated constraints"),
            ));
        }
        let home = self.declaration_scope_node(scope);
        if home.as_ref().kind != ScopeKind::Namespace {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a concept must be defined at namespace scope"),
            ));
        }
        let decl_name = decl.name.get().must();
        let previous = self.names_.find(home.as_ref(), decl_name);
        if previous.is_some_and(|entry| entry.value.is_some() || entry.r#type.is_some()) {
            return Err(Self::error(
                self,
                location,
                Message::new(c"a concept name is already declared"),
            ));
        }
        for i in 0..self.template_entities_.len().saturating_sub(1) {
            if self.template_entities_.at(i).as_ref().pack.get() {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"a concept parameter pack must be last"),
                ));
            }
        }
        let definition = cpp_try!(self.new_entity_node::<ConceptEntity>(
            EntityKind::Concept,
            Some(decl_name),
            Some(home),
            self.types_.fundamental_ref(FundamentalType::Bool),
        ));
        let predicate = definition.upcast::<ConstraintPredicate>();
        let head = {
            let entities = SwapTemplateEntities::new(&self.template_entities_);
            cpp_try!(self.template_head(template_list.get(), template_scope, &entities.entities))
        };
        predicate.set_same_link(|p| &p.head, Some(head));
        predicate.set_link(|p| &p.parameters, Some(scope));
        let constraint = decl.constraint.get().must();
        predicate.set_link_node(|p| &p.definition, Some(constraint));
        predicate.as_ref().set_location(location);
        cpp_try!(self.check_constraint_definition(constraint, scope));
        let binding = cpp_try!(self.new_binding_node(
            BindingKind::Concept,
            Some(decl_name),
            Some(predicate.upcast::<Entity>()),
            predicate.as_ref().base.r#type.get(),
        ));
        Self::print_in_node(home, binding);
        Self::declare_in(self, home, binding)?;
        Ok(())
    }

    #[inline(never)]
    pub(super) fn concept_reference(
        &self,
        expr: Node<'a, IdExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        if let Some(known) = expr_ref.base_.facts.get()
            && known.flags() & kFolded != 0
        {
            return Ok(Some(known));
        }
        let name = expr_ref.name.get().must().get();
        let found = cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
        if self.failed() {
            return Ok(None);
        }
        let Some(binding) = found
            .binding
            .filter(|binding| !found.ambiguous && binding.kind == BindingKind::Concept)
        else {
            cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"a concept-id must name a concept"),
                false,
            ));
            return Ok(None);
        };
        let last = name.last_component();
        if !last.has_arguments {
            cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"a concept name requires template arguments"),
                false,
            ));
            return Ok(None);
        }
        let definition_node = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<ConstraintPredicate>()
            .cast::<ConceptEntity>();
        let definition = definition_node.as_ref();
        let mut arguments = TypeList::new();
        if !cpp_try!(self.concept_arguments(definition_node, last, scope, &mut arguments, None)) {
            return Ok(None);
        }
        let facts = cpp_try!(self.new_facts_node(
            expr.upcast(),
            definition.base.base.r#type.get(),
            ValueCategory::PRValue,
        ));
        facts.set_link(
            |f| &f.entity,
            Some(definition_node.upcast::<ConstraintPredicate>().upcast()),
        );
        let facts_ref = facts.as_ref();
        let status = cpp_try!(self.concept_result(definition_node, &arguments, name.location));
        if status == ConstraintStatus::Dependent {
            facts_ref.or_flags(kValueDependentUse);
            self.names_.note_value_parameter_use();
        } else {
            facts_ref.set_value(u64::from(status == ConstraintStatus::Satisfied));
            facts_ref.or_flags(kFolded);
        }
        Ok(Some(facts_ref))
    }

    pub(super) fn concept_arguments(
        &self,
        definition: ArenaNode<'a, ConceptEntity>,
        component: &'a NameComponent,
        scope: ArenaNode<'a, Scope>,
        arguments: &mut TypeList<'a>,
        leading_type: Option<&'a Type>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut given = TypeList::new();
        let head = definition.get_same_link(|c| &c.base.head).must();
        if !cpp_try!(self.template_arguments(
            component,
            scope,
            &mut given,
            Some(head.as_ref()),
            leading_type,
        )) || self.failed()
        {
            return Ok(false);
        }
        cpp_try!(self.default_template_arguments(head, &mut given, component.location, None));
        if self.failed() {
            return Ok(false);
        }
        if !cpp_try!(self.match_template_arguments(
            head.as_ref(),
            given.as_slice(),
            arguments,
            false,
            component.location,
            false,
        )) {
            return Self::substitution_error(
                self,
                component.location,
                Message::new(c"concept arguments do not match its parameters"),
                false,
            );
        }
        Ok(true)
    }

    pub(super) fn concept_result(
        &self,
        definition: ArenaNode<'a, ConceptEntity>,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<ConstraintStatus, AnalyzerFailure> {
        self.predicate_result(
            definition.upcast::<ConstraintPredicate>(),
            arguments,
            location,
        )
    }

    #[inline(never)]
    pub(super) fn predicate_result(
        &self,
        definition: ArenaNode<'a, ConstraintPredicate>,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<ConstraintStatus, AnalyzerFailure> {
        for &argument in arguments.iter() {
            if let Some(argument) = argument
                && self.dependent_type(argument)
            {
                return Ok(ConstraintStatus::Dependent);
            }
        }
        Ok(
            if cpp_try!(self.predicate_satisfied(definition, arguments, location)) {
                ConstraintStatus::Satisfied
            } else {
                ConstraintStatus::Unsatisfied
            },
        )
    }

    pub(super) fn concept_constraint(
        &self,
        name: &'a Name,
        ty: &'a Type,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<ConstraintStatus, AnalyzerFailure> {
        let found = cpp_try!(self.lookup_name(name, scope, LookupFilter::Ordinary));
        if self.failed() {
            return Ok(ConstraintStatus::Unsatisfied);
        }
        let definition = if !found.ambiguous
            && let Some(binding) = found.binding
            && binding.kind == BindingKind::Concept
        {
            binding
                .get_same_link(|b| &b.entity)
                .and_then(ArenaNode::downcast::<ConstraintPredicate>)
                .and_then(ArenaNode::downcast::<ConceptEntity>)
        } else {
            None
        };
        let Some(definition) = definition.filter(|definition| {
            definition.as_ref().base.head.get().is_some_and(|head| {
                head.parameter_list()
                    .first()
                    .is_some_and(|p| !p.non_type.get() && !p.template_template.get())
            })
        }) else {
            cpp_try!(Self::substitution_error(
                self,
                name.location,
                Message::new(c"a type-constraint must name a type concept"),
                false,
            ));
            return Ok(ConstraintStatus::Unsatisfied);
        };
        let mut arguments = TypeList::new();
        if !cpp_try!(self.concept_arguments(
            definition,
            name.last_component(),
            scope,
            &mut arguments,
            Some(ty),
        )) {
            return Ok(ConstraintStatus::Unsatisfied);
        }
        self.concept_result(definition, &arguments, name.location)
    }

    pub(super) fn predicate_satisfied(
        &self,
        definition_node: ArenaNode<'a, ConstraintPredicate>,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let definition = definition_node.as_ref();
        let probe = SpecializationKey {
            primary: ptr::from_ref(&definition.base),
            arguments: KeySlice::from_slice(arguments.as_slice()),
        };
        if let Some(known) = self.concept_evaluations_.find_by(&probe) {
            if known.state.get() == FactState::InProgress {
                return Err(Self::error(
                    self,
                    location,
                    Message::new(c"recursive concept satisfaction"),
                ));
            }
            return Ok(known.satisfied.get());
        }
        let evaluation = cpp_try!(self.arena_.alloc_node(ConceptEvaluation {
            state: Cell::new(FactState::InProgress),
            satisfied: Cell::new(false),
        }))
        .as_ref();
        let copied_arguments = cpp_try!(self.arena_.copy_slice(arguments.as_slice()));
        let key = SpecializationKey {
            primary: ptr::from_ref(&definition.base),
            arguments: KeySlice::from_slice(copied_arguments),
        };
        cpp_try!(self.concept_evaluations_.insert(&key, &evaluation));

        let depth = cpp_try!(Self::enter_instantiation(
            self,
            self.instantiation_depth_.get().wrapping_add(1),
            location,
        ));
        let head = definition.head.get();
        InstantiationContext::with(
            self,
            depth,
            false,
            head.map_or(NameLookup::kNoLimit, TemplateHead::ordinal),
            || {
                let substitution = SoftSubstitution::new(self);
                let owner = definition_node.get_same_link(|d| &d.base.owner).must();
                let frame = if head.is_none() {
                    owner
                } else {
                    cpp_try!(self.instantiation_frame(
                        self.arena_.own_graph(definition.parameters.handle().must()),
                        copied_arguments,
                        owner,
                        None,
                        None,
                    ))
                };
                self.unevaluated_
                    .set(self.unevaluated_.get().wrapping_add(1));
                evaluation.satisfied.set(cpp_try!(
                    self.type_constraints_satisfied(definition, arguments, frame)
                ));
                if evaluation.satisfied.get()
                    && let Some(def_expr) = definition.definition.node()
                {
                    evaluation
                        .satisfied
                        .set(cpp_try!(self.constraint_satisfied(def_expr, frame)));
                }
                if evaluation.satisfied.get()
                    && let Some(trailing_expr) = definition.trailing.node()
                {
                    let mut body = BodyContext::zeroed();
                    body.this_type = definition.this_type.get();
                    let satisfied = cpp_try!(self.with_body_context(body, || {
                        let trailing_scope =
                            cpp_try!(self.constraint_trailing_scope(definition, arguments));
                        self.constraint_satisfied(trailing_expr, trailing_scope)
                    }));
                    evaluation.satisfied.set(satisfied);
                }
                evaluation
                    .satisfied
                    .set(evaluation.satisfied.get() && !substitution.failed());
                self.unevaluated_
                    .set(self.unevaluated_.get().wrapping_sub(1));
                evaluation.state.set(FactState::Done);
                Ok(evaluation.satisfied.get())
            },
        )
    }
}
