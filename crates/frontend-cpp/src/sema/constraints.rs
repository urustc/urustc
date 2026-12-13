//! Translation of dev/src/sema/constraints.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_clone_h::{CloneFailure, CloneFailureKind, SyntaxCloner};
use super::ast_expressions_h::{BinaryExpr, Expr, ParenExpr, RequirementKind, RequiresExpr};
use super::ast_names_h::Name;
use super::ast_types_h::Declarator;
use super::expression_facts_h::{ExprFacts, ValueCategory, kFolded, kValueDependentUse};
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::{ScratchContext, SoftSubstitution};
use super::semantic_graph_h::{Binding, Scope, ScopeKind};
use super::semantic_types_h::Constant;
use super::small_list_h::SmallList;
use super::template_packs_h::FrameExpander;
use super::template_records_h::{ConstraintStatus, TypeList};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::{CppDefault, cpp_try};
use std::{mem::MaybeUninit, ptr};

fn clone_failure(error: CloneFailure<AnalyzerFailure>) -> AnalyzerFailure {
    match error.into_kind() {
        CloneFailureKind::Allocation(e) => AnalyzerFailure::Allocation(e),
        CloneFailureKind::Expansion(e) => e,
    }
}

fn declarator_name<'t>(
    mut declarator: Option<RefNode<'t, Declarator>>,
) -> Option<RefNode<'t, Name>> {
    while let Some(current) = declarator {
        if let Some(name) = current.get().name.get() {
            return Some(name);
        }
        declarator = current.get().nested.get();
    }
    None
}

#[derive(Clone, Copy)]
struct PendingBinary<'a>(Node<'a, BinaryExpr>);

impl CppDefault for PendingBinary<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn constraint_operand(
        &self,
        expr: Node<'a, Expr>,
        scope: &'a Scope,
    ) -> Result<Node<'a, Expr>, AnalyzerFailure> {
        let mut expander = cpp_try!(FrameExpander::new(self, Some(scope)));
        let mut cloner = SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
        let Some(source) = expr.downcast::<RequiresExpr>() else {
            return Ok(cpp_try!(cloner.expr(Some(expr)).map_err(clone_failure)).must());
        };
        let mut arena = self.arena_.as_discard_arena();
        let mut copy = cpp_try!(arena.copy_node(source));
        copy.base_.facts.clear();
        let parameters = cpp_try!(
            cloner
                .parameter_clause(source.get().parameters.get())
                .map_err(clone_failure)
        );
        copy.set_ref(|r| &r.parameters, parameters);
        if !cloner.parameter_packs().is_empty() {
            copy.set_ref(|r| &r.pattern_parameters, source.get().parameters.get());
            let packs = cpp_try!(arena.alloc_copy_slice(cloner.parameter_packs().as_slice()));
            copy.set_list(|r| &r.parameter_packs, packs);
        }
        Ok(copy.publish_derived().upcast())
    }

    #[inline(never)]
    pub(super) fn requires_expression(
        &self,
        expr: Node<'a, RequiresExpr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<Option<&'a ExprFacts>, AnalyzerFailure> {
        let expr_ref = expr.get();
        if let Some(facts) = expr_ref.base_.facts.get() {
            if facts.flags() & kFolded != 0 {
                return Ok(Some(facts));
            }
            if self.template_depth_.get() != 0 && facts.flags() & kValueDependentUse != 0 {
                self.names_.note_value_parameter_use();
                return Ok(Some(facts));
            }
        }
        let result = cpp_try!(self.new_facts_node(
            expr.upcast(),
            self.types_.fundamental_ref(FundamentalType::Bool),
            ValueCategory::PRValue,
        ))
        .as_ref();
        let saved_expression_scope = self.expression_scope_.get();
        let mut templated = false;
        let mut enclosing = Some(scope.as_ref());
        while let Some(current) = enclosing {
            templated = templated || current.kind == ScopeKind::TemplateParameters;
            enclosing = current.parent.get();
        }
        let _scratch = cpp_try!(ScratchContext::new(self));
        let saved_unevaluated = self.unevaluated_.get();
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        if templated {
            let substitution = SoftSubstitution::new(self);
            result.set_value(u64::from(
                cpp_try!(self.requirements_satisfied(expr_ref, scope)) && !substitution.failed(),
            ));
        } else {
            result.set_value(u64::from(cpp_try!(
                self.requirements_satisfied(expr_ref, scope)
            )));
        }
        self.unevaluated_.set(saved_unevaluated);
        self.expression_scope_.set(saved_expression_scope);
        if result.flags() & kValueDependentUse != 0 {
            self.names_.note_value_parameter_use();
        } else {
            result.or_flags(kFolded);
        }
        Ok(Some(result))
    }

    #[inline(never)]
    pub(super) fn requirement_parameters(
        &self,
        expr: &'a RequiresExpr,
        scope: &mut ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if let Some(clause) = expr.parameters.get() {
            let clause = clause.get();
            let local =
                cpp_try!(self.new_scope_node(ScopeKind::Function, Some(*scope), None, None, None,));
            let local_ref = local.as_ref();
            Scope::set_dumped(local_ref, false);
            let mut parameters = TypeList::new();
            let void = self.types_.fundamental_ref(FundamentalType::Void).must();
            for (i, slot) in clause.parameters.as_slice().iter().enumerate() {
                let parameter = slot.get().must().get();
                let Some(ty) = cpp_try!(self.parameter_type(parameter, local)) else {
                    return Ok(false);
                };
                if self.failed() {
                    return Ok(false);
                }
                let name_node = declarator_name(parameter.declarator.get());
                let sole_unnamed = clause.parameters.len() == 1 && name_node.is_none();
                if sole_unnamed && self.template_depth_.get() != 0 && self.dependent_type(ty) {
                    clause.dependent_sole.set(true);
                }
                if ptr::eq(ty.unqualified_type(), void) {
                    if sole_unnamed && !clause.dependent_sole.get() {
                        break;
                    }
                    return Self::substitution_error(
                        self,
                        parameter.location,
                        Message::new(c"void requires-expression parameter"),
                        false,
                    );
                }
                let object = cpp_try!(self.parameter_object_type(ty));
                if let Some(name_node) = name_node {
                    let name = name_node.get();
                    let identifier = name.last_component().identifier();
                    if self.template_depth_.get() != 0 {
                        cpp_try!(self.check_template_parameter_name(
                            Some(scope.as_ref()),
                            identifier,
                            name.location,
                        ));
                    }
                    let previous = self.names_.find(local_ref, identifier.must());
                    if previous.is_some_and(|entry| entry.value.is_some()) {
                        return Err(Self::error(
                            self,
                            name.location,
                            Message::new(c"duplicate requires-expression parameter"),
                        ));
                    }
                }
                if self.template_depth_.get() != 0 && self.dependent_type(object) {
                    parameter.requirement_type_dependent.set(true);
                }
                let binding = cpp_try!(self.declare_parameter(local, clause, i as u32, object));
                Binding::set_dependent(
                    binding.as_ref(),
                    parameter.requirement_type_dependent.get(),
                );
                if !expr.parameter_packs.is_empty() {
                    cpp_try!(parameters.push(Some(object)));
                }
            }
            *scope = local;
            if let Some(pattern_parameters) = expr.pattern_parameters.get() {
                *scope = cpp_try!(self.parameter_pack_scope(
                    local,
                    pattern_parameters.get(),
                    expr.parameter_packs.as_slice(),
                    parameters.as_slice(),
                ));
            }
        }
        Ok(true)
    }

    pub(super) fn requirements_satisfied(
        &self,
        expr: &'a RequiresExpr,
        mut scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        if !cpp_try!(self.requirement_parameters(expr, &mut scope)) {
            return Ok(false);
        }
        let scope_node = scope;
        let scope = scope_node.as_ref();
        let defer = || {
            expr.base_.facts.get().must().or_flags(kValueDependentUse);
            Ok(false)
        };
        if self.template_depth_.get() != 0 && !expr.parameters.is_null() {
            let mut parameter = scope.bindings.get();
            while let Some(parameter_ref) = parameter {
                if let Some(ty) = parameter_ref.r#type.get()
                    && self.dependent_type(ty)
                {
                    return defer();
                }
                parameter = parameter_ref.next.get();
            }
        }
        for requirement in expr.requirements.as_slice() {
            if requirement.kind == RequirementKind::Type {
                let mut expander = cpp_try!(FrameExpander::new(self, Some(scope)));
                let mut cloner =
                    SyntaxCloner::new(self.arena_.as_discard_arena(), true, expander.get());
                let Some(written) = cpp_try!(
                    cloner
                        .type_id(requirement.r#type.get())
                        .map_err(clone_failure)
                ) else {
                    return Ok(false);
                };
                let Some(ty) = cpp_try!(self.type_id(written.get(), scope_node)) else {
                    return Ok(false);
                };
                if self.failed() {
                    return Ok(false);
                }
                if self.template_depth_.get() != 0 && self.dependent_type(ty) {
                    return defer();
                }
                continue;
            }
            let req_expr = requirement.expression.get();
            if self.template_depth_.get() != 0
                && cpp_try!(self.instantiation_dependent(req_expr, scope, true))
            {
                return defer();
            }
            let req_expr = req_expr.must();
            if requirement.kind == RequirementKind::Nested {
                if !cpp_try!(self.constraint_satisfied(req_expr, scope_node)) {
                    return Ok(false);
                }
                continue;
            }
            let operand = cpp_try!(self.constraint_operand(req_expr, scope));
            let Some(facts) = cpp_try!(self.typed_value(Some(operand), scope_node)) else {
                return Ok(false);
            };
            if self.failed() {
                return Ok(false);
            }
            if requirement.is_noexcept && cpp_try!(self.may_throw(operand, 0)) {
                return Ok(false);
            }
            if let Some(return_constraint) = requirement.return_constraint.get() {
                let facts_ty = facts.r#type.get().must();
                let ty = if facts.category() == ValueCategory::PRValue {
                    facts_ty
                } else {
                    cpp_try!(
                        self.types_
                            .reference(facts_ty, facts.category() == ValueCategory::XValue)
                    )
                };
                let status =
                    cpp_try!(self.concept_constraint(return_constraint.get(), ty, scope_node));
                if status == ConstraintStatus::Dependent {
                    return defer();
                }
                if status == ConstraintStatus::Unsatisfied {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn constraint_satisfied(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let mut pending = SmallList::<PendingBinary<'a>, 16>::new();
        let mut current = Some(expr);
        while let Some(mut node) = current {
            while let Some(paren) = node.downcast::<ParenExpr>() {
                node = paren.get().inner.get();
            }
            if let Some(binary) = node.downcast::<BinaryExpr>()
                && (binary.op == TokenKind::OP_LAND || binary.op == TokenKind::OP_LOR)
            {
                cpp_try!(pending.push(PendingBinary(binary)));
                current = binary.get().left.get();
                continue;
            }
            let value = if self.soft_substitution_.get() == 0 {
                let operand = cpp_try!(self.constraint_operand(node, scope.as_ref()));
                cpp_try!(self.atomic_constraint_satisfied(operand, scope))
            } else {
                let substitution = SoftSubstitution::new(self);
                let operand = cpp_try!(self.constraint_operand(node, scope.as_ref()));
                cpp_try!(self.atomic_constraint_satisfied(operand, scope)) && !substitution.failed()
            };
            current = None;
            while let Some(PendingBinary(binary)) = pending.pop() {
                if value == (binary.op == TokenKind::OP_LAND) {
                    current = binary.get().right.get();
                    break;
                }
            }
            if current.is_none() {
                return Ok(value);
            }
        }
        unreachable!("nonempty constraint expression")
    }

    pub(super) fn atomic_constraint_satisfied(
        &self,
        expr: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(facts) = cpp_try!(self.typed(Some(expr), scope)) else {
            return Ok(false);
        };
        if self.failed() {
            return Ok(false);
        }
        let bool_type = self.types_.fundamental_ref(FundamentalType::Bool).must();
        if facts
            .r#type
            .get()
            .is_none_or(|ty| !ptr::eq(ty.unqualified_type(), bool_type))
        {
            return Err(Self::error(
                self,
                expr.location,
                Message::new(c"a constraint must have type bool"),
            ));
        }
        let mut value = Constant::zero();
        if !cpp_try!(self.integral_constant(expr, Some(scope), &mut value)) {
            return Err(Self::error(
                self,
                expr.location,
                Message::new(c"a constraint must be a constant expression"),
            ));
        }
        Ok(value.bits != 0)
    }
}
