//! Translation of dev/src/sema/template_constraints.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use super::ast_clone_h::{CloneFailure, CloneFailureKind, SyntaxCloner};
use super::ast_expressions_h::{
    BinaryExpr, Expr, ExprKind, ParenExpr, RequirementKind, RequiresExpr,
};
use super::ast_names_h::{Name, TemplateParameterList};
use super::ast_types_h::TypeParameterConstraintNode;
use super::entity_records_h::EntityKind;
use super::fundamental_type_h::FundamentalType;
use super::instantiation_context_h::ScratchContext;
use super::placeholder_words_h::{Word, kWordAbsent, kWordNode};
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::TypeKind;
use super::small_list_h::SmallList;
use super::template_records_h::{
    ConstraintPredicate, ConstraintStatus, TemplateHead, TypeConstraint, TypeList,
};
use super::token_kind_h::TokenKind;
use crate::compat::arena_h::ArenaNode;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};
use crate::compat::reentrant::Slot;
use crate::compat::{CppDefault, cpp_try};
use std::{mem::MaybeUninit, ptr};

fn clone_failure(error: CloneFailure<AnalyzerFailure>) -> AnalyzerFailure {
    match error.into_kind() {
        CloneFailureKind::Allocation(e) => AnalyzerFailure::Allocation(e),
        CloneFailureKind::Expansion(e) => e,
    }
}

struct ConstraintKeying<'s> {
    state: &'s Slot<bool>,
    previous: bool,
}

impl<'s> ConstraintKeying<'s> {
    fn new(state: &'s Slot<bool>) -> Self {
        let previous = state.replace(true);
        Self { state, previous }
    }
}

impl Drop for ConstraintKeying<'_> {
    fn drop(&mut self) {
        self.state.set(self.previous);
    }
}

#[derive(Clone, Copy)]
struct TypeConstraintDraft<'a> {
    name: RefNode<'a, Name>,
    index: u32,
}

impl CppDefault for TypeConstraintDraft<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[derive(Clone, Copy)]
struct PendingExprNode<'a>(Node<'a, Expr>);

impl CppDefault for PendingExprNode<'_> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn constraint_words(
        &self,
        expr: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<bool, AnalyzerFailure> {
        let _keying = ConstraintKeying::new(&self.constraint_keying_);
        let Some(expr) = expr else {
            cpp_try!(self.decltype_words_.push_u64(kWordAbsent));
            return Ok(true);
        };
        self.decltype_words_plain(Some(expr), scope.must())
    }

    pub(super) fn constraint_name_words(
        &self,
        name: &'a Name,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let _keying = ConstraintKeying::new(&self.constraint_keying_);
        self.name_words(name, scope, true, None, None)
    }

    pub(super) fn template_constraint(
        &self,
        head: Option<&'a TemplateHead>,
    ) -> Option<ArenaNode<'a, ConstraintPredicate>> {
        if !self.cxx20_.get() {
            return None;
        }
        let head = head?;
        let index = self
            .template_constraint_index_
            .find(ptr::from_ref(head).cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.template_constraints_.at(index as usize))
        }
    }

    pub(super) fn current_template_constraint(&self) -> Option<Node<'a, Expr>> {
        if !self.cxx20_.get() {
            return None;
        }
        let scope = self.template_scope_.get()?;
        let index = self.template_clause_index_.find(scope.as_ptr().cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.template_clauses_.at(index as usize))
        }
    }

    pub(super) fn HasTypeConstraints(list: &TemplateParameterList) -> bool {
        for item in list.parameters.as_slice() {
            let parameter = item.get().must();
            if TypeParameterConstraintNode(parameter).is_some() {
                return true;
            }
        }
        false
    }

    #[inline(never)]
    pub(super) fn attach_template_constraint(
        &self,
        head: ArenaNode<'a, TemplateHead>,
        parameters: ArenaNode<'a, Scope>,
        list: &'a TemplateParameterList,
    ) -> Result<(), AnalyzerFailure> {
        let parameters_ref = parameters.as_ref();
        let predicate = cpp_try!(self.new_entity_node::<ConstraintPredicate>(
            EntityKind::ConstraintPredicate,
            None,
            parameters.get_same_link(|s| &s.parent),
            self.types_.fundamental_ref(FundamentalType::Bool),
        ));
        let predicate_ref = predicate.as_ref();
        predicate.set_same_link(|p| &p.head, Some(head));
        predicate.set_link(|p| &p.parameters, Some(parameters));
        let definition = if self
            .template_list_
            .get()
            .is_some_and(|current| ptr::eq(list, current.get()))
        {
            self.current_template_constraint()
        } else {
            None
        };
        predicate.set_link_node(|p| &p.definition, definition);
        predicate_ref.set_location(list.location);
        let mut constraints = SmallList::<TypeConstraintDraft<'a>, 4>::new();
        for (i, slot) in list.parameters.as_slice().iter().enumerate() {
            let i = i as u32;
            let parameter_node = slot.get().must();
            let Some(name) = TypeParameterConstraintNode(parameter_node) else {
                continue;
            };
            let parameter = head.as_ref().parameter_list()[i as usize];
            let ty = if parameter.non_type.get() {
                cpp_try!(self.synthesized_type(i))
            } else {
                parameter.base.r#type.get().must().canonical_type()
            };
            cpp_try!(self.names_.with_parameter_prefix(
                parameters_ref,
                parameters_ref,
                i,
                || -> Result<(), AnalyzerFailure> {
                    cpp_try!(self.concept_constraint(name.get(), ty, parameters));
                    cpp_try!(constraints.push(TypeConstraintDraft { name, index: i }));
                    Ok(())
                }
            ));
        }
        let slice = cpp_try!(
            self.arena_
                .alloc_zeroed_cell_slice::<TypeConstraint>(constraints.len())
        );
        for (idx, draft) in constraints.iter().enumerate() {
            let item = slice.node_at(idx);
            item.set_link_ref_node(|t| &t.name, Some(draft.name));
            item.as_ref().index.set(draft.index);
        }
        predicate.set_packed_cell_slice(|p| &p.type_constraints, slice);
        if let Some(definition) = predicate_ref.definition.node() {
            cpp_try!(self.check_constraint_definition(definition, parameters));
        }
        cpp_try!(self.template_constraint_index_.set(
            head.as_ptr().cast(),
            self.template_constraints_.len() as u32,
        ));
        cpp_try!(self.template_constraints_.push(predicate));
        Ok(())
    }

    #[inline(never)]
    pub(super) fn type_constraints_satisfied(
        &self,
        predicate: &'a ConstraintPredicate,
        arguments: &TypeList<'a>,
        frame: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        let constraints = predicate.type_constraint_list();
        if constraints.is_empty() {
            return Ok(true);
        }
        let parameters_scope = predicate.parameters.get().must();
        for constraint in constraints {
            let idx = constraint.index.get();
            let satisfied =
                cpp_try!(self.names_.with_parameter_prefix(
                    frame.as_ref(),
                    parameters_scope,
                    idx,
                    || -> Result<bool, AnalyzerFailure> {
                        let argument = arguments[idx as usize].must();
                        let value_type = predicate.head.get().must().parameter_list()[idx as usize]
                            .value_type
                            .get();
                        let count = if argument.kind == TypeKind::Pack {
                            argument.param_count() as usize
                        } else {
                            1
                        };
                        let source_name = constraint.name.get().must();
                        for element in 0..count {
                            let mut cloner = SyntaxCloner::<AnalyzerFailure>::new(
                                self.arena_.as_discard_arena(),
                                true,
                                None,
                            );
                            let name = cpp_try!(
                                cloner
                                    .name(Some(RefNode::from_ref(source_name)), true)
                                    .map_err(clone_failure)
                            )
                            .must()
                            .get();
                            let mut ty = if argument.kind == TypeKind::Pack {
                                argument.param_list()[element]
                            } else {
                                argument
                            };
                            if let Some(value_type) = value_type {
                                if ty.kind != TypeKind::Value {
                                    return Ok(false);
                                }
                                let Some(deduced) = cpp_try!(self.deduced_value_placeholder(
                                    value_type,
                                    ty.element_type().must(),
                                )) else {
                                    return Ok(false);
                                };
                                ty = deduced;
                            }
                            if cpp_try!(self.concept_constraint(name, ty, frame))
                                == ConstraintStatus::Unsatisfied
                                || self.failed()
                            {
                                return Ok(false);
                            }
                        }
                        Ok(true)
                    }
                ));
            if !satisfied {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn template_constraints_equivalent(
        &self,
        head: Option<&'a TemplateHead>,
        expression: Option<Node<'a, Expr>>,
        list: Option<&'a TemplateParameterList>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<bool, AnalyzerFailure> {
        let earlier = self.template_constraint(head).map(ArenaNode::as_ref);
        let earlier_params = earlier
            .and_then(|e| e.parameters.handle())
            .map(|h| self.arena_.own_graph(h));
        if !cpp_try!(self.constraints_equivalent(
            earlier.and_then(|e| e.definition.node()),
            earlier_params,
            expression,
            scope,
        )) {
            return Ok(false);
        }
        let earlier_list = earlier.map_or(&[][..], |predicate| predicate.type_constraint_list());
        let mut index = 0usize;
        if let Some(list) = list {
            for (i, slot) in list.parameters.as_slice().iter().enumerate() {
                let i = i as u32;
                let parameter = slot.get().must();
                if let Some(next) = TypeParameterConstraintNode(parameter) {
                    if index == earlier_list.len() || earlier_list[index].index.get() != i {
                        return Ok(false);
                    }
                    let base = self.decltype_words_.len();
                    let known = {
                        let parameters = earlier_params.must();
                        let parameters_ref = parameters.as_ref();
                        let earlier_name = earlier_list[index].name.get().must();
                        cpp_try!(self.names_.with_parameter_prefix(
                            parameters_ref,
                            parameters_ref,
                            i,
                            || self.constraint_name_words(earlier_name, parameters),
                        ))
                    };
                    let middle = self.decltype_words_.len();
                    let known = if known {
                        let scope = scope.must();
                        let scope_ref = scope.as_ref();
                        cpp_try!(
                            self.names_
                                .with_parameter_prefix(scope_ref, scope_ref, i, || self
                                    .constraint_name_words(next.get(), scope),)
                        )
                    } else {
                        false
                    };
                    let equal = known && self.decltype_words_.halves_equal(base, middle);
                    self.decltype_words_.truncate(base);
                    if !equal {
                        return Ok(false);
                    }
                    index += 1;
                }
            }
        }
        Ok(index == earlier_list.len())
    }

    #[inline(never)]
    pub(super) fn check_constraint_definition(
        &self,
        expression: Node<'a, Expr>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let mut pending = SmallList::<PendingExprNode<'a>, 16>::new();
        cpp_try!(pending.push(PendingExprNode(expression)));
        let _scratch = cpp_try!(ScratchContext::new(self));
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_add(1));
        let bool_type = self.types_.fundamental_ref(FundamentalType::Bool).must();
        while let Some(PendingExprNode(mut expr)) = pending.pop() {
            while let Some(paren) = expr.downcast::<ParenExpr>() {
                expr = paren.get().inner.get();
            }
            if let Some(binary) = expr.downcast::<BinaryExpr>()
                && (binary.op == TokenKind::OP_LAND || binary.op == TokenKind::OP_LOR)
            {
                cpp_try!(pending.push(PendingExprNode(binary.get().right.get().must(),)));
                cpp_try!(pending.push(PendingExprNode(binary.get().left.get().must(),)));
                continue;
            }
            cpp_try!(self.expression_walk(Some(expr), scope, true));
            if cpp_try!(self.type_dependent(Some(expr), scope))
                || cpp_try!(self.instantiation_dependent(Some(expr), scope.as_ref(), true))
            {
                continue;
            }
            let facts = cpp_try!(self.typed(Some(expr), scope));
            if facts.is_none_or(|facts| {
                facts
                    .r#type
                    .get()
                    .is_none_or(|ty| !ptr::eq(ty.unqualified_type(), bool_type))
            }) {
                return Err(Self::error(
                    self,
                    expr.location,
                    Message::new(c"a constraint must have type bool"),
                ));
            }
        }
        self.unevaluated_
            .set(self.unevaluated_.get().wrapping_sub(1));
        Ok(())
    }

    pub(super) fn template_constraints_satisfied(
        &self,
        head: Option<&'a TemplateHead>,
        arguments: &TypeList<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(predicate) = self.template_constraint(head) else {
            return Ok(true);
        };
        Ok(
            cpp_try!(self.predicate_result(predicate, arguments, location))
                != ConstraintStatus::Unsatisfied,
        )
    }

    pub(super) fn constraints_equivalent(
        &self,
        first: Option<Node<'a, Expr>>,
        earlier: Option<ArenaNode<'a, Scope>>,
        next: Option<Node<'a, Expr>>,
        scope: Option<ArenaNode<'a, Scope>>,
    ) -> Result<bool, AnalyzerFailure> {
        let (first, next) = match (first, next) {
            (None, None) => return Ok(true),
            (None, Some(_)) | (Some(_), None) => return Ok(false),
            (Some(first), Some(next)) => (first, next),
        };
        if ptr::eq(first.as_ptr(), next.as_ptr())
            && match (earlier, scope) {
                (Some(a), Some(b)) => ptr::eq(a.as_ref(), b.as_ref()),
                (None, None) => true,
                _ => false,
            }
        {
            return Ok(true);
        }
        let base = self.decltype_words_.len();
        let known = cpp_try!(self.constraint_words(Some(first), earlier));
        let middle = self.decltype_words_.len();
        let known = known && cpp_try!(self.constraint_words(Some(next), scope));
        let equivalent = known && self.decltype_words_.halves_equal(base, middle);
        self.decltype_words_.truncate(base);
        Ok(equivalent)
    }

    #[inline(never)]
    pub(super) fn requires_words(
        &self,
        expr: &'a RequiresExpr,
        mut scope: ArenaNode<'a, Scope>,
    ) -> Result<bool, AnalyzerFailure> {
        cpp_try!(
            self.decltype_words_
                .push_u64(Word(kWordNode, u64::from(ExprKind::Requires.0)))
        );
        if !expr.parameters.is_null() && !cpp_try!(self.requirement_parameters(expr, &mut scope)) {
            return Ok(false);
        }
        let clause = expr.parameters.get();
        let count = clause.map_or(0, |clause| clause.get().parameters.len());
        cpp_try!(self.decltype_words_.push_u64(u64::from(count)));
        if let Some(clause) = clause {
            for slot in clause.get().parameters.as_slice() {
                let parameter = slot.get().must().get();
                let Some(ty) = cpp_try!(self.parameter_type(parameter, scope)) else {
                    return Ok(false);
                };
                if self.failed() {
                    return Ok(false);
                }
                cpp_try!(self.decltype_words_.push_p0(Some(ty.canonical_type())));
            }
        }
        cpp_try!(
            self.decltype_words_
                .push_u64(u64::from(expr.requirements.len()))
        );
        for requirement in expr.requirements.as_slice() {
            cpp_try!(
                self.decltype_words_.push_u64(
                    u64::from(requirement.kind.0) | u64::from(requirement.is_noexcept) << 8
                )
            );
            if requirement.kind == RequirementKind::Type {
                let Some(written) = requirement.r#type.get() else {
                    return Ok(false);
                };
                let Some(ty) = cpp_try!(self.type_id(written.get(), scope)) else {
                    return Ok(false);
                };
                if self.failed() {
                    return Ok(false);
                }
                cpp_try!(self.decltype_words_.push_p0(Some(ty.canonical_type())));
            } else if !cpp_try!(self.decltype_words_plain(requirement.expression.get(), scope)) {
                return Ok(false);
            }
            if let Some(return_constraint) = requirement.return_constraint.get() {
                if !cpp_try!(self.name_words(return_constraint.get(), scope, true, None, None)) {
                    return Ok(false);
                }
            } else {
                cpp_try!(self.decltype_words_.push_u64(kWordAbsent));
            }
        }
        Ok(true)
    }
}
