//! Translation of dev/src/sema/aggregates.h.
//! Borrow only the reached links and keep the original pointer identities.
#![forbid(unsafe_code)]
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind, ParenExpr};
use super::conversions_h::{ClassOf, IsComplex};
use super::entity_records_h::{ClassEntity, DataMember, VariableEntity};
use super::semantic_types_h::{Type, TypeKind};
use super::string_literals_h::IsCharacterArrayElement;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use std::ptr;

pub fn CTransparentUnionAbiTypeRef(ty: &Type) -> &Type {
    if ty.transparent_union() {
        ty.unqualified_type()
            .class_entity()
            .must()
            .members
            .get()
            .must()
            .variable
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
    } else {
        ty
    }
}

pub fn CTransparentUnionAbiType(ty: &Type) -> *const Type {
    ptr::from_ref(CTransparentUnionAbiTypeRef(ty))
}

pub fn IsAggregateClass(entity: &ClassEntity) -> bool {
    !entity.not_aggregate.get()
        && (entity.bases.ptr().is_null() || entity.aggregate_bases.get())
        && !entity.polymorphic.get()
        && entity.inherits_constructors.ptr().is_null()
}

pub fn MemberInitialized(member: &DataMember) -> bool {
    let Some(variable) = member.variable.get_as::<VariableEntity>() else {
        return false;
    };
    if !variable.member_initializer.is_null() {
        return true;
    }
    let cls = if variable.base.name.get().is_null() && !member.bit_field.get() {
        variable
            .base
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
    } else {
        None
    };
    cls.is_some_and(|entity| entity.anonymous.get() && entity.members_initialized.get())
}

pub fn UnionListMemberRef(entity: &ClassEntity, empty: bool) -> Option<&DataMember> {
    let mut first: Option<&DataMember> = None;
    let mut cursor = entity.members.get();
    while let Some(member) = cursor {
        if member.bit_field.get() && member.variable.get().must().name.get().is_null() {
            cursor = member.next.get();
            continue;
        }
        if !empty || MemberInitialized(member) {
            return Some(member);
        }
        if first.is_none() {
            first = Some(member);
        }
        cursor = member.next.get();
    }
    first
}

pub fn UnionListMember(entity: &ClassEntity, empty: bool) -> *const DataMember {
    UnionListMemberRef(entity, empty).map_or(ptr::null(), ptr::from_ref)
}

pub fn ListUnionMemberRef<'a>(
    entity: &'a ClassEntity,
    list: Option<Node<'a, BracedInitList>>,
    next: u32,
) -> Option<&'a DataMember> {
    if let Some(list) = list
        && let Some(member) = list.get().union_member.get()
        && member.variable.get().must().owner.ptr() == entity.scope.ptr()
    {
        return Some(member);
    }
    UnionListMemberRef(entity, list.is_none_or(|list| next >= list.elements.len()))
}

pub fn ListUnionMember(
    entity: &ClassEntity,
    list: Option<Node<'_, BracedInitList>>,
    next: u32,
) -> *const DataMember {
    if let Some(list) = list
        && let Some(member) = list.get().union_member.get()
        && member.variable.get().must().owner.ptr() == entity.scope.ptr()
    {
        return member;
    }
    UnionListMember(entity, list.is_none_or(|list| next >= list.elements.len()))
}

pub fn IsSubaggregate(r#type: &Type) -> bool {
    if r#type.kind == TypeKind::LValueReference || r#type.kind == TypeKind::RValueReference {
        return false;
    }
    if r#type.kind == TypeKind::Array {
        return true;
    }
    r#type
        .unqualified_type()
        .class_entity()
        .is_some_and(IsAggregateClass)
}

pub fn InitializesSubaggregate(member: &Type, element: Node<'_, Expr>) -> bool {
    let mut e = element;
    while let Some(paren) = e.downcast::<ParenExpr>() {
        e = paren.get().inner.get();
    }
    let Some(r#type) = e.get().facts.get().and_then(|facts| facts.r#type.get()) else {
        return false;
    };
    if member.kind == TypeKind::Array {
        return IsCharacterArrayElement(member.element_type().must())
            && e.kind == ExprKind::Literal
            && r#type.kind == TypeKind::Array;
    }
    let cls = ClassOf(member);
    // The outer expression and the unwrapped operand can carry different facts.
    let conversion = element
        .get()
        .facts
        .get()
        .and_then(|facts| facts.conversion.borrow());
    !cls.is_null()
        && (ClassOf(r#type) == cls
            || conversion
                .and_then(|conversion| conversion.target.borrow())
                .is_some_and(|target| ClassOf(target) == cls))
}

pub fn PartList(r#type: &Type, list: Option<Node<'_, BracedInitList>>) -> bool {
    !(r#type.kind == TypeKind::LValueReference || r#type.kind == TypeKind::RValueReference)
        && IsComplex(r#type)
        && list.must().elements.len() == 2
}

pub fn LaneList(r#type: &Type, list: Option<Node<'_, BracedInitList>>) -> bool {
    if r#type.kind == TypeKind::LValueReference || r#type.kind == TypeKind::RValueReference {
        return false;
    }
    if r#type.unqualified_type().kind != TypeKind::Vector {
        return PartList(r#type, list);
    }
    let list = list.must();
    let element = if list.elements.len() == 1 {
        list.get()
            .elements
            .get(0)
            .must()
            .get()
            .must()
            .get()
            .facts
            .get()
    } else {
        None
    };
    element
        .and_then(|facts| facts.r#type.get())
        .is_none_or(|element_type| element_type.unqualified.ptr() != r#type.unqualified.ptr())
}
