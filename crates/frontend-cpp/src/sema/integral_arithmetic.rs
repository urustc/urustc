//! Target integral representation; bool and bit-precise width one are distinct.
use crate::compat::CppDefault;
use std::mem::MaybeUninit;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralKind {
    pub bits: u32,
    pub is_signed: bool,
    pub is_bool: bool,
    pub is_bit_precise: bool,
}
impl IntegralKind {
    pub const fn new(bits: u32, is_signed: bool, is_bool: bool, is_bit_precise: bool) -> Self {
        Self {
            bits,
            is_signed,
            is_bool,
            is_bit_precise,
        }
    }
}
impl CppDefault for IntegralKind {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

pub use super::integral_arithmetic_cpp::{
    BitIntStorage, CommonType, CommonTypeRef, ConvertIntegral, ConvertWideIntegral,
    HeldAsWideConstant, IntegralCompare, IntegralKindOf, IntegralOperation, IntegralShift,
    IsIntegralType, IsScopedEnumeration, IsSignedConstant, IsSignedType, IsWideIntegral,
    PromotedType, PromotedTypeRef, Representable, SmallestTypeFor, SmallestTypeForRef, WideCompare,
    WideOperation, WideShift,
};

use super::semantic_types_h::{Type, TypeKind};

#[inline]
pub fn IsBooleanEnumeration(r#type: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    r#type.kind == TypeKind::Enum && IntegralKindOf(r#type, &mut kind) && kind.is_bool
}
