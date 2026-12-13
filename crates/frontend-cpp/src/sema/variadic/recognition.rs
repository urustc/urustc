#![forbid(unsafe_code)]
//! Translation of dev/src/sema/variadic.cpp.
use super::conversions_h::ClassOf;
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Type, TypeKind};
use super::target_model_h::{Target, pointer_va_list};
use crate::compat::node::Must as _;

pub fn IsVaList(ty: &Type) -> bool {
    let mut ty = ty.unqualified_type();
    if pointer_va_list(ty.layout_flags.target()) {
        return ty.kind == TypeKind::Pointer
            && ty.element_type().must().kind == TypeKind::Fundamental
            && ty.element_type().must().fundamental == FundamentalType::Char
            && ty.element_type().must().cv == 0;
    }
    if ty.layout_flags.target() == Target::AArch64Linux {
        return !ClassOf(ty).is_null()
            && ty
                .entity
                .get()
                .must()
                .name
                .borrow()
                .is_some_and(|name| name.spelling_cstr() == c"__va_list");
    }
    if ty.kind == TypeKind::Array || ty.kind == TypeKind::Pointer {
        ty = ty.element_type().must();
    }
    !ClassOf(ty).is_null()
        && ty
            .unqualified_type()
            .entity
            .get()
            .must()
            .name
            .borrow()
            .is_some_and(|name| name.spelling_cstr() == c"__va_list_tag")
}
