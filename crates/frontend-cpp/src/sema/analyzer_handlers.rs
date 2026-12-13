//! Translation of dev/src/sema/analyzer_handlers.cpp.
#![forbid(unsafe_code)]

use super::analyzer_bodies_cpp::handler_queries::{Declared, Query, Syntax, TypeId};
use super::analyzer_h::AnalyzerFailure;
use super::ast_expressions_h::{Expr, ThrowExpr};
use super::ast_statements_h::{ExceptionDeclaration, TryStmt};
use super::expression_facts_h::{ExprFacts, ValueCategory, kBoundMember, kOverloadSet};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::TypeKind;
use crate::compat::node::Must as _;

fn WithoutParentheses<'a, 'id>(mut expr: Syntax<'a, 'id, Expr>) -> Syntax<'a, 'id, Expr> {
    while let Some(inner) = expr.parenthesized() {
        expr = inner;
    }
    expr
}

pub(super) fn throw_operand<'a, 'id>(
    query: Query<'a, '_, 'id>,
    operand: Syntax<'a, 'id, Expr>,
    location: u32,
) -> Result<Option<TypeId<'id>>, AnalyzerFailure> {
    let Some(facts) = query.typed(operand)? else {
        return Ok(None);
    };
    if !query.check_resolved(operand)? {
        return Ok(None);
    }
    if facts.type_id().is_none() || facts.flags() & (kOverloadSet | kBoundMember) != 0 {
        return Err(query.error(location, c"a throw operand that is not a value"));
    }
    let mut ty = facts.type_id().must();
    if ty.is_void() {
        return Err(query.error(location, c"a throw operand of type void (15.1p3)"));
    }
    if let Some(element) = ty.array_element() {
        ty = query.pointer(element)?;
    } else if ty.kind() == TypeKind::Function {
        ty = query.pointer(ty)?;
    }
    let ty = ty.unqualified();
    let Some(class) = ty.class() else {
        if let Some(pointee) = ty.pointee()
            && !pointee.unqualified().is_void()
            && pointee.kind() != TypeKind::Function
            && !query.complete_pointee(ty, location)?
        {
            return Err(query.error(
                location,
                c"a throw operand pointing to an incomplete type (15.1p3)",
            ));
        }
        query.convert(operand, ty)?;
        return Ok(Some(ty));
    };
    if !query.require_complete(class)? || !class.has_scope() {
        return Err(query.error(
            location,
            c"a throw operand of incomplete class type (15.1p3)",
        ));
    }
    if !query.check_abstract(ty, location)? {
        return Ok(None);
    }
    query.check_destruction(ty, location)?;
    query.set_expression_scope();
    let inner = WithoutParentheses(operand);
    let named = query.automatic_entity(operand);
    let (try_parent, default_parent) = query.body_parents();
    let mut automatic = named.is_some_and(|entity| {
        default_parent.is_none() || !query.encloses(entity.owner(), default_parent)
    });
    let mut current = query.scope();
    while automatic {
        let named = named.must();
        if current == named.owner() {
            break;
        }
        if let Some(scope) = current
            && scope.default_parameters()
            && named.owner().must().default_parameters()
            && query.same_default_root(scope, named.owner())
        {
            break;
        }
        if current.is_none_or(|scope| {
            (scope.kind() != ScopeKind::Block
                && (default_parent.is_none() || !scope.default_parameters()))
                || (try_parent.is_some() && scope.parent() == try_parent)
        }) {
            automatic = false;
        } else {
            current = current.and_then(|scope| scope.parent());
        }
    }
    let mut chosen = query.candidate();
    let as_rvalue = automatic && query.moves_from(class, operand, &mut chosen)?;
    let object = query.facts_of(inner);
    let category = object.category();
    if as_rvalue {
        object.set_category(ValueCategory::XValue);
    }
    query.record_copy(class, ty, operand, location, as_rvalue.then_some(&chosen))?;
    object.set_category(category);
    Ok(Some(ty))
}

pub(super) fn throw_expression<'a, 'id>(
    query: Query<'a, '_, 'id>,
    expr: Syntax<'a, 'id, ThrowExpr>,
) -> Result<Option<&'id ExprFacts>, AnalyzerFailure> {
    if query.exceptions_disabled_in_body() {
        return Err(query.error(
            expr.node().base_.location,
            c"throw is disabled by -fno-exceptions",
        ));
    }
    let thrown = if let Some(operand) = query.throw_argument(expr) {
        throw_operand(query, operand, expr.node().base_.location)?
    } else {
        None
    };
    if !expr.node().operand.is_null() && thrown.is_none() {
        return Ok(None);
    }
    query.publish_throw(expr, thrown)
}

pub(super) fn try_statement<'a, 'id>(
    query: Query<'a, '_, 'id>,
    stmt: Syntax<'a, 'id, TryStmt>,
) -> Result<(), AnalyzerFailure> {
    if query.exceptions_disabled_in_body() {
        return Err(query.error(
            stmt.node().base_.location,
            c"try is disabled by -fno-exceptions",
        ));
    }
    let saved = query.try_parent();
    query.enter_try_body();
    query.compound(stmt)?;
    query.restore_try_parent(saved);
    query.handlers(stmt)?;
    query.finish_try_handlers();
    Ok(())
}

pub(super) fn exception_declaration<'a, 'id>(
    query: Query<'a, '_, 'id>,
    exception: Syntax<'a, 'id, ExceptionDeclaration>,
    info: Declared<'id>,
    location: u32,
) -> Result<(), AnalyzerFailure> {
    let mut ty = info.type_id();
    if ty.kind() == TypeKind::RValueReference {
        return Err(query.error(location, c"a handler of rvalue reference type (15.3p1)"));
    }
    if let Some(element) = ty.array_element() {
        ty = query.pointer(element)?;
    } else if ty.kind() == TypeKind::Function {
        ty = query.pointer(ty)?;
    }
    let object = if ty.is_reference() {
        ty.element().must()
    } else {
        ty
    };
    if let Some(pointee) = object.unqualified().pointee()
        && !pointee.unqualified().is_void()
        && pointee.kind() != TypeKind::Function
        && let Some(class) = pointee.class()
        && !query.require_complete(class)?
    {
        return Err(query.error(
            location,
            c"a handler of pointer to incomplete type (15.3p1)",
        ));
    }
    let cls = object.class();
    if let Some(cls) = cls
        && !query.require_complete(cls)?
    {
        return Err(query.error(location, c"a handler of incomplete class type (15.3p1)"));
    }
    if cls.is_some() && !ty.is_reference() && !query.check_abstract(object, location)? {
        return Ok(());
    }
    query.publish_exception_type(exception, ty);
    if !info.has_name() && (cls.is_none() || ty.is_reference() || !query.semantic()) {
        return Ok(());
    }
    let name = info.name();
    let variable = query.new_variable(name, ty)?;
    variable.set_defined();
    let binding = query.new_binding(name, variable, ty)?;
    if name.is_some() {
        query.print_in(binding);
        query.declare_in(binding)?;
    }
    query.publish_exception_binding(exception, binding);
    query.mark_catch_parameter(variable)?;
    if let Some(cls) = cls
        && !ty.is_reference()
        && query.semantic()
    {
        let mut deleted = false;
        variable.set_constructor(query.subobject_copy(cls, object, &mut deleted)?);
        if variable.constructor().is_none() || deleted {
            return Err(query.error(
                location,
                c"a handler's class object without an accessible copy constructor (15.3p16)",
            ));
        }
        query.check_special_access(variable.constructor().must(), cls, location)?;
        query.odr_use(variable.constructor().must())?;
        query.check_destruction(object, location)?;
    }
    Ok(())
}
