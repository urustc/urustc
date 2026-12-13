//! Translation of dev/src/sema/template_dependence.cpp.
//! Source expression dependence, fixed keys and operand checks.
#![forbid(unsafe_code)]

use super::analyzer_h::AnalyzerFailure;
use super::ast_expressions_h::*;
use super::ast_names_h::{Name, NameComponent, NameComponentKind};
use super::entity_records_h::ClassEntity;
use super::gnu_builtins_h::{GnuTrait, IsGnuTypeTransform, IsTypeofOperand};
use super::semantic_graph_h::{BindingKind, Scope, ScopeKind};
use super::template_fixed_expressions_cpp::Dependence;
use super::template_records_h::TemplateRole;
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, RefNode};

fn templated_class(scope: &Scope) -> bool {
    scope.kind == ScopeKind::Class
        && scope.entity.get_as::<ClassEntity>().is_some_and(|class| {
            class.templ.get().is_some_and(|facts| {
                facts.role.get() == TemplateRole::Template
                    || facts.role.get() == TemplateRole::Pattern
                    || facts.role.get() == TemplateRole::Partial
            })
        })
}

pub(super) fn templated_class_scope(mut scope: Option<&Scope>) -> bool {
    while let Some(current) = scope {
        if templated_class(current) {
            return true;
        }
        scope = current.parent.get();
    }
    false
}

impl<'g, 'a> Dependence<'g, 'a> {
    pub(super) fn type_dependent(
        &self,
        expr: Option<Node<'a, Expr>>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(expr) = expr else {
            return Ok(false);
        };
        let analyzer = self.analyzer();
        crate::compat::cpp_try!(analyzer.check_stack(expr.location));
        Ok(match expr.kind {
            ExprKind::Id => {
                crate::compat::cpp_try!(self.dependent_name_expression(
                    expr.cast::<IdExpr>().get().name.get().must(),
                    false,
                ))
            }
            ExprKind::Concept
            | ExprKind::Requires
            | ExprKind::Literal
            | ExprKind::SizeofPack
            | ExprKind::Sizeof
            | ExprKind::TypeTrait
            | ExprKind::Delete
            | ExprKind::Throw => false,
            ExprKind::BuiltinTrait => {
                let t = expr.cast::<BuiltinTraitExpr>();
                if t.r#trait == GnuTrait::BitInt {
                    return Ok(t.operand.is_null()
                        || crate::compat::cpp_try!(
                            self.instantiation_dependent(t.get().operand.get().must(),)
                        ));
                }
                if (IsTypeofOperand(t.r#trait)
                    || t.r#trait == GnuTrait::RealPart
                    || t.r#trait == GnuTrait::ImagPart)
                    && !t.operand.is_null()
                {
                    return self.type_dependent(t.get().operand.get());
                }
                if !IsGnuTypeTransform(t.r#trait)
                    && !IsTypeofOperand(t.r#trait)
                    && t.r#trait != GnuTrait::VaArg
                    && t.r#trait != GnuTrait::ConvertVector
                    && t.r#trait != GnuTrait::BitCast
                {
                    return Ok(false);
                }
                let id = t.get().types.get(0).must().get().must();
                crate::compat::cpp_try!(self.type_id_dependent(id))
            }
            ExprKind::KeywordLiteral => {
                expr.cast::<KeywordLiteralExpr>().keyword == TokenKind::KW_THIS
                    && templated_class_scope(self.scope())
            }
            ExprKind::Paren => crate::compat::cpp_try!(
                self.type_dependent(Some(expr.cast::<ParenExpr>().get().inner.get()))
            ),
            ExprKind::Binary | ExprKind::Assign => {
                let b = expr.cast::<BinaryExpr>();
                crate::compat::cpp_try!(self.type_dependent(b.get().left.get()))
                    || crate::compat::cpp_try!(self.type_dependent(b.get().right.get()))
            }
            ExprKind::Conditional => {
                let c = expr.cast::<ConditionalExpr>();
                crate::compat::cpp_try!(self.type_dependent(c.get().condition.get()))
                    || crate::compat::cpp_try!(self.type_dependent(c.get().then_expr.get()))
                    || crate::compat::cpp_try!(self.type_dependent(c.get().else_expr.get()))
            }
            ExprKind::Unary | ExprKind::Postfix => {
                crate::compat::cpp_try!(
                    self.type_dependent(expr.cast::<UnaryExpr>().get().operand.get())
                )
            }
            ExprKind::Call => {
                let c = expr.cast::<CallExpr>();
                let callee = c.get().callee.node().must();
                let dependent_callee = if callee.kind == ExprKind::Id {
                    crate::compat::cpp_try!(self.dependent_name_expression(
                        callee.cast::<IdExpr>().get().name.get().must(),
                        true,
                    ))
                } else {
                    crate::compat::cpp_try!(self.type_dependent(Some(callee)))
                };
                if dependent_callee {
                    return Ok(true);
                }
                for i in 0..c.arguments.len() as usize {
                    if crate::compat::cpp_try!(
                        self.type_dependent(c.get().arguments.as_slice()[i].get())
                    ) {
                        return Ok(true);
                    }
                }
                false
            }
            ExprKind::Subscript => {
                let s = expr.cast::<SubscriptExpr>();
                crate::compat::cpp_try!(self.type_dependent(s.get().base.get()))
                    || crate::compat::cpp_try!(self.type_dependent(s.get().index.get()))
            }
            ExprKind::Member => {
                let m = expr.cast::<MemberExpr>();
                if crate::compat::cpp_try!(self.type_dependent(m.get().base.node())) {
                    return Ok(true);
                }
                let name = m.get().member.get().must();
                for component in name.get().components.iter() {
                    if component.kind != NameComponentKind::Identifier
                        || (component.has_arguments
                            && (!analyzer.precise_dependence_.get()
                                || std::ptr::from_ref(component) != name.last()
                                || !crate::compat::cpp_try!(
                                    self.fixed_template_arguments(component)
                                )))
                    {
                        return Ok(true);
                    }
                }
                false
            }
            ExprKind::Cast => {
                let c = expr.cast::<CastExpr>();
                crate::compat::cpp_try!(self.type_id_dependent(c.get().r#type.get().must()))
                    || crate::compat::cpp_try!(self.type_dependent(c.get().operand.get()))
            }
            ExprKind::BracedInit => {
                let list = expr.cast::<BracedInitList>();
                for i in 0..list.elements.len() as usize {
                    if crate::compat::cpp_try!(
                        self.type_dependent(list.get().elements.as_slice()[i].get())
                    ) {
                        return Ok(true);
                    }
                }
                false
            }
            ExprKind::FunctionalCast => {
                if !analyzer.precise_dependence_.get() {
                    return Ok(true);
                }
                let c = expr.cast::<FunctionalCastExpr>();
                if self.functional_type_dependent(c)? {
                    return Ok(true);
                }
                if let Some(braced) = c.get().braced.get() {
                    return self.type_dependent(Some(braced.upcast()));
                }
                for i in 0..c.arguments.len() as usize {
                    if crate::compat::cpp_try!(
                        self.type_dependent(c.get().arguments.as_slice()[i].get())
                    ) {
                        return Ok(true);
                    }
                }
                false
            }
            _ => true,
        })
    }

    pub(super) fn dependent_name_expression(
        &self,
        name: RefNode<'a, Name>,
        call: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let mut fixed_template_id = false;
        for component in name.get().components.iter() {
            if component.kind != NameComponentKind::Identifier {
                return Ok(true);
            }
            if !component.has_arguments {
                continue;
            }
            if !self.analyzer().precise_dependence_.get()
                || std::ptr::from_ref(component) != name.last()
                || !self.fixed_template_arguments(component)?
            {
                return Ok(true);
            }
            fixed_template_id = true;
        }
        let found = if !name.qualified() {
            self.unqualified(name)?
        } else {
            let Some(prefix) = self.prefix(name)? else {
                return Ok(true);
            };
            let scope = prefix.scope();
            let mut enclosing = if scope.kind == ScopeKind::Enum {
                scope.parent.get()
            } else {
                Some(scope)
            };
            while let Some(owner) = enclosing {
                if owner.kind == ScopeKind::Namespace {
                    break;
                }
                if owner.kind != ScopeKind::Class
                    || owner.entity.is_null()
                    || templated_class(owner)
                    || owner.parent.is_null()
                {
                    return Ok(true);
                }
                enclosing = owner.parent.get();
            }
            prefix.qualified(name)?
        };
        if !found.found() || found.ambiguous() || found.binding().must().entity.is_null() {
            return Ok(!found.found() && !name.qualified());
        }
        let binding = found.binding().must();
        let entity = binding.entity.get().must();
        if let Some(owner) = entity.owner.get()
            && owner.kind == ScopeKind::Class
            && templated_class_scope(Some(owner))
        {
            return Ok(true);
        }
        Ok(match binding.kind {
            BindingKind::Variable => found.entity_type_dependent(),
            BindingKind::Parameter => found.parameter_type_dependent(),
            BindingKind::Enumerator => false,
            BindingKind::Function => !fixed_template_id && found.function_type_dependent(call),
            _ => true,
        })
    }

    pub(super) fn fixed_template_arguments(
        &self,
        component: &'a NameComponent,
    ) -> Result<bool, AnalyzerFailure> {
        for arg in component.arguments.iter() {
            if !self.fixed_argument(arg)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn check_fixed_operands(
        &self,
        node: Node<'a, Expr>,
        level: u32,
    ) -> Result<(), AnalyzerFailure> {
        if level > 64 {
            return Ok(());
        }
        match node.kind {
            ExprKind::Call | ExprKind::Member => {
                self.analyzer().precise_dependence_.set(true);
                let fixed = !crate::compat::cpp_try!(self.type_dependent(Some(node)))
                    && !self.analyzer().failed()
                    && crate::compat::cpp_try!(self.is_fixed_expression(node));
                self.analyzer().precise_dependence_.set(false);
                if self.analyzer().failed() {
                    return Ok(());
                }
                if fixed {
                    let depth = self.analyzer().template_depth_.get();
                    self.analyzer().template_depth_.set(0);
                    crate::compat::cpp_try!(self.determine_fixed_type(node));
                    self.analyzer().template_depth_.set(depth);
                    return Ok(());
                }
                if node.kind == ExprKind::Member {
                    return self.check_fixed_child(
                        node.cast::<MemberExpr>().get().base.node(),
                        level.wrapping_add(1),
                    );
                }
                let call = node.cast::<CallExpr>();
                let mut callee = call.get().callee.node().must();
                while let Some(paren) = callee.downcast::<ParenExpr>() {
                    callee = paren.get().inner.get();
                }
                if let Some(member) = callee.downcast::<MemberExpr>() {
                    crate::compat::cpp_try!(
                        self.check_fixed_child(member.get().base.node(), level.wrapping_add(1),)
                    );
                }
                for i in 0..call.arguments.len() as usize {
                    crate::compat::cpp_try!(self.check_fixed_child(
                        call.get().arguments.as_slice()[i].get(),
                        level.wrapping_add(1),
                    ));
                }
            }
            ExprKind::Paren => {
                return self.check_fixed_child(
                    Some(node.cast::<ParenExpr>().get().inner.get()),
                    level.wrapping_add(1),
                );
            }
            ExprKind::Binary | ExprKind::Assign => {
                let b = node.cast::<BinaryExpr>();
                crate::compat::cpp_try!(
                    self.check_fixed_child(b.get().left.get(), level.wrapping_add(1),)
                );
                return self.check_fixed_child(b.get().right.get(), level.wrapping_add(1));
            }
            ExprKind::Conditional => {
                let c = node.cast::<ConditionalExpr>();
                crate::compat::cpp_try!(
                    self.check_fixed_child(c.get().condition.get(), level.wrapping_add(1),)
                );
                crate::compat::cpp_try!(
                    self.check_fixed_child(c.get().then_expr.get(), level.wrapping_add(1),)
                );
                return self.check_fixed_child(c.get().else_expr.get(), level.wrapping_add(1));
            }
            ExprKind::Unary | ExprKind::Postfix => {
                return self.check_fixed_child(
                    node.cast::<UnaryExpr>().get().operand.get(),
                    level.wrapping_add(1),
                );
            }
            ExprKind::FunctionalCast => {
                let c = node.cast::<FunctionalCastExpr>();
                for i in 0..c.arguments.len() as usize {
                    crate::compat::cpp_try!(self.check_fixed_child(
                        c.get().arguments.as_slice()[i].get(),
                        level.wrapping_add(1),
                    ));
                }
            }
            ExprKind::Cast => {
                return self.check_fixed_child(
                    node.cast::<CastExpr>().get().operand.get(),
                    level.wrapping_add(1),
                );
            }
            _ => (),
        }
        Ok(())
    }

    fn check_fixed_child(
        &self,
        child: Option<Node<'a, Expr>>,
        level: u32,
    ) -> Result<(), AnalyzerFailure> {
        if level > 64 {
            return Ok(());
        }
        self.check_fixed_operands(child.must(), level)
    }
}
