//! Translation of dev/src/sema/template_parameter_objects.cpp.
#![forbid(unsafe_code)]

use super::analyzer_h::AnalyzerFailure;
use super::class_templates_cpp::parameter_object_queries::{
    Constant, Expression, Lexical, Objects, Restore, Ty, Types,
};
use super::constant_values_h::ValueKind;
use super::conversions_cpp::IsScalar;
use super::entity_records_h::EntityKind;
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Access, DeducedClassParameter, Type, TypeKind};
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use crate::compat::{cpp_try, long_double::LongDouble};

pub(super) fn structural_class_type<'s>(
    graph: &Objects<'s, '_>,
    ty: Ty<'s>,
) -> Result<bool, AnalyzerFailure> {
    let Some(class) = cpp_try!(graph.structural_class(ty)) else {
        return Ok(false);
    };
    let mut bases = class.bases();
    while let Some(base) = bases {
        if base.access() != Access::Public
            || !cpp_try!(structural_class_type(graph, base.base_type()))
        {
            return Ok(false);
        }
        bases = base.next();
    }
    let mut members = class.members();
    while let Some(member) = members {
        let variable = member.variable();
        if variable.kind() == EntityKind::Variable {
            if member.access() != Access::Public || variable.is_mutable() {
                return Ok(false);
            }
            let mut element = variable.value_type();
            while let Some(nested) = element.array_element() {
                element = nested;
            }
            if !IsScalar(element.record())
                && element.record().kind != TypeKind::LValueReference
                && !cpp_try!(structural_class_type(graph, element))
            {
                return Ok(false);
            }
        }
        members = member.next();
    }
    Ok(true)
}

fn ZeroSubobject(value: &Type) -> bool {
    let cls = value
        .element_type()
        .must()
        .unqualified_type()
        .class_entity();
    cls.is_none_or(|cls| cls.key.get() != TokenKind::KW_UNION)
        && value.bound == 0
        && value.param_count() == 0
        && value.entity.is_null()
}

fn FloatingBits(value: LongDouble, kind: FundamentalType) -> u64 {
    if kind == FundamentalType::Float {
        u64::from(value.to_float().to_bits())
    } else {
        value.to_double().to_bits()
    }
}

fn structural_value<'s>(
    graph: &Objects<'s, '_>,
    value: Constant<'s>,
) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
    let ty = value.value_type().canonical();
    let record = value.record();
    if let Some(bits) = value.constant_bits() {
        return graph.encode_scalar(ty, bits);
    }
    if record.kind() == ValueKind::Floating {
        if ty.record().fundamental == FundamentalType::Float {
            let bits = FloatingBits(value.floating(), FundamentalType::Float);
            return graph.encode_scalar(ty, bits);
        }
        if ty.record().fundamental == FundamentalType::Double {
            let bits = FloatingBits(value.floating(), FundamentalType::Double);
            return graph.encode_scalar(ty, bits);
        }
        return Ok(None);
    }
    if record.kind() == ValueKind::Pointer || record.kind() == ValueKind::MemberPointer {
        return graph.encode_address(value);
    }
    if record.kind() != ValueKind::Class && record.kind() != ValueKind::Array {
        return Ok(None);
    }
    let class = ty.class();
    let union_value = class.filter(|class| class.key() == TokenKind::KW_UNION);
    let mut elements = Types::new();
    if let Some(union) = union_value {
        if let Some(active_value) = value.active_union_element(union) {
            let Some(active) = cpp_try!(structural_value(graph, active_value)) else {
                return Ok(None);
            };
            cpp_try!(elements.push(active));
        }
    } else {
        let mut members = class.and_then(|class| class.members());
        for i in 0..record.count() {
            if class.is_some_and(|c| i >= c.base_count()) {
                let member = members.must();
                if member.bit_field() && member.variable().name_is_null() {
                    members = member.next();
                    continue;
                }
                members = member.next();
            }
            let Some(element) = cpp_try!(structural_value(graph, value.element(i))) else {
                return Ok(None);
            };
            cpp_try!(elements.push(element));
        }
        while elements
            .last()
            .is_some_and(|element| ZeroSubobject(element.record()))
        {
            elements.pop();
        }
    }
    graph.encode_aggregate(ty, &elements, record.extra())
}

pub(super) fn class_template_argument<'s>(
    graph: &Objects<'s, '_>,
    restore: Restore<'s, '_>,
    expr: Expression<'s>,
    mut scope: Lexical<'s>,
    mut target: Option<Ty<'s>>,
) -> Result<Option<Ty<'s>>, AnalyzerFailure> {
    let location = expr.location();
    let mut initializer = graph.initializer(expr, location);
    if let Some(declared) = target {
        if DeducedClassParameter(declared.record()) {
            target = cpp_try!(graph.deduce(declared, expr, scope, location));
        }
    } else {
        target = graph.source_type(expr);
    }
    let structural = if let Some(ty) = target {
        cpp_try!(structural_class_type(graph, ty))
    } else {
        false
    };
    let mut source = graph.new_source();
    let mut value = None;
    if structural && !graph.failed() {
        let target = target.must();
        cpp_try!(graph.initialize_source(&mut source, target, &mut initializer, scope, location));
        if !graph.failed() {
            value = cpp_try!(graph.evaluate(&source, &initializer));
        }
    }
    restore.restore();
    if graph.failed() {
        return Ok(None);
    }
    let argument = if let Some(value) = value {
        cpp_try!(structural_value(graph, value))
    } else {
        None
    };
    let Some(argument) = argument else {
        cpp_try!(graph.reject(location));
        return Ok(None);
    };
    if !graph.cached(argument) {
        while let Some(parent) = graph.parent(scope) {
            scope = parent;
        }
        cpp_try!(graph.publish(argument, &source, value.must(), scope));
    }
    Ok(Some(argument))
}

pub(super) fn template_argument_object_use<'s>(
    graph: &Objects<'s, '_>,
    argument: Ty<'s>,
    location: u32,
) -> Result<Expression<'s>, AnalyzerFailure> {
    graph.object_use(argument, location)
}
