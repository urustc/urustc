//! Translation of dev/src/sema/constant_values.h.
//! Tagged strict-provenance constant values and places backed by
//! `compat::tagged_const`. `ConstValue` is the non-`Copy` published arena twin
//! (48B, align 16); `ConstValueDraft<'a>` is its `Copy` scratch/evaluator twin
//! (48B, align 16) that automatically implements `EraseInArena<'a, Stored = ConstValue>`.
#![forbid(unsafe_code)]

pub use super::constant_floating_cpp::Binary128FromHost;
pub use super::constant_interpreter_cpp::{LaneVector, PlaceOf};
use super::entity_records_h::{DataMember, Entity, VariableEntity};
use super::fundamental_type_h::FundamentalType;
pub use super::integral_arithmetic_cpp::{HeldAsConstant, WideHigh, WideOf};
use super::integral_arithmetic_h::{ConvertWideIntegral, IntegralKind, IntegralKindOf};
use super::semantic_types_h::{Type, TypeKind};
pub use super::template_addresses_cpp::ArgumentPointer;
use crate::compat::tagged_const::{
    ConstEntityRef as GenericConstEntityRef, ConstVariantRef as GenericConstVariantRef,
    TaggedConstDraft, TaggedConstStored, TaggedPlace,
};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, long_double::LongDouble};

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ValueKind(pub u8);
impl ValueKind {
    pub const Indeterminate: Self = Self(0);
    pub const OutsideLifetime: Self = Self(1);
    pub const Integer: Self = Self(2);
    pub const Floating: Self = Self(3);
    pub const Binary128: Self = Self(4);
    pub const Pointer: Self = Self(5);
    pub const MemberPointer: Self = Self(6);
    pub const Array: Self = Self(7);
    pub const Class: Self = Self(8);
    pub const CArrayInitializer: Self = Self(9);
}
impl Zeroed for ValueKind {
    const ZEROED: Self = Self::Indeterminate;
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RootKind(pub u8);
impl RootKind {
    pub const Null: Self = Self(0);
    pub const Variable: Self = Self(1);
    pub const Literal: Self = Self(2);
    pub const Function: Self = Self(3);
    pub const Object: Self = Self(4);
    pub const Temporary: Self = Self(5);
    pub const TypeInfo: Self = Self(6);
    pub const Parameter: Self = Self(7);
    pub const Unknown: Self = Self(8);
    pub const Allocation: Self = Self(9);
    pub const CompoundLiteral: Self = Self(10);
    // The target-width integer bits are in the address offset.
    pub const AbsoluteAddress: Self = Self(11);
    pub const LabelAddress: Self = Self(12);
}
impl Zeroed for RootKind {
    const ZEROED: Self = Self::Null;
}

pub const kValueZeroed: u8 = 1;
pub const kPastEnd: u8 = 2;
pub const kInvalidView: u8 = 4;
pub const kArrayPrefix: u8 = 8;
pub const kArrayTailZero: u8 = 16;
pub const kSharedElements: u8 = 32;
pub const kClassZero: u8 = 64;
pub const kMutableSubobject: u8 = 128;

// Rust has no x87 scalar type. This wrapper supplies the frozen union's
// alignment/size; LongDouble retains precisely its ten initialized value bytes.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct ConstFloating {
    pub value: LongDouble,
}

pub type ConstValue = TaggedConstStored<
    ValueKind,
    RootKind,
    ConstFloating,
    Entity,
    super::ast_expressions_h::Expr,
    Type,
    super::subobject_address_h::UnionSelection,
    super::constant_c_array_h::CArrayConstant,
>;

pub type ConstValueDraft<'a> = TaggedConstDraft<
    'a,
    ValueKind,
    RootKind,
    ConstFloating,
    Entity,
    super::ast_expressions_h::Expr,
    Type,
    super::subobject_address_h::UnionSelection,
    super::constant_c_array_h::CArrayConstant,
>;

pub type ConstEntityRef<'a> =
    GenericConstEntityRef<'a, Entity, super::ast_expressions_h::Expr, Type, ConstValue>;

pub type ConstVariantRef<'a> =
    GenericConstVariantRef<'a, DataMember, super::subobject_address_h::UnionSelection>;

pub type ConstPlace<'a> = TaggedPlace<
    'a,
    RootKind,
    Entity,
    super::ast_expressions_h::Expr,
    Type,
    super::subobject_address_h::UnionSelection,
    DataMember,
    VariableEntity,
    ConstValue,
>;

const _: () = {
    assert!(std::mem::size_of::<ConstValue>() == 48);
    assert!(std::mem::align_of::<ConstValue>() == 16);
    assert!(std::mem::size_of::<ConstValueDraft<'_>>() == 48);
    assert!(std::mem::align_of::<ConstValueDraft<'_>>() == 16);
    assert!(std::mem::size_of::<ConstPlace<'_>>() == urc_memory::host_layout(48, 56));
    assert!(std::mem::align_of::<ConstPlace<'_>>() == 8);
};

#[inline(always)]
pub fn SetErasedReferent<'a>(pointer: &mut ConstValueDraft<'a>, referent: Option<&'a Type>) {
    pointer.set_erased_referent(referent);
}

#[inline(always)]
pub fn ErasedReferent<'a>(pointer: &ConstValueDraft<'a>) -> Option<&'a Type> {
    pointer.erased_referent()
}

#[inline(always)]
pub fn PointerTo<'a>(place: &ConstPlace<'a>, r#type: Option<&'a Type>) -> ConstValueDraft<'a> {
    place.to_pointer_value(ValueKind::Pointer, r#type)
}

#[inline(always)]
pub fn NullMemberPointer<'a>(r#type: Option<&'a Type>) -> ConstValueDraft<'a> {
    let mut value = ConstValueDraft::zero();
    value.kind = ValueKind::MemberPointer;
    value.set_type(r#type);
    value
}

#[inline(always)]
pub fn IntegerValue<'a>(r#type: Option<&'a Type>, bits: u64) -> ConstValueDraft<'a> {
    let mut value = ConstValueDraft::zero();
    value.kind = ValueKind::Integer;
    value.set_type(r#type);
    value.set_bits(bits);
    let bare = r#type.map(Type::unqualified_type);
    if bare.is_some_and(|bare| {
        bare.kind == TypeKind::Enum
            || (bare.kind == TypeKind::BitInt && bare.bound > 64)
            || (bare.kind == TypeKind::Fundamental
                && (bare.fundamental == FundamentalType::Int128
                    || bare.fundamental == FundamentalType::UnsignedInt128))
    }) {
        value.set_high_bits(WideHigh(r#type, bits));
    }
    value
}

pub type WideBits = u128;

#[inline(always)]
pub fn WideValue<'a>(r#type: &'a Type, mut bits: WideBits) -> ConstValueDraft<'a> {
    let mut kind = IntegralKind::new(0, false, false, false);
    if r#type.unqualified_type().kind == TypeKind::BitInt && IntegralKindOf(r#type, &mut kind) {
        bits = ConvertWideIntegral(bits, kind);
    }
    let mut value = IntegerValue(Some(r#type), bits as u64);
    value.set_high_bits((bits >> 64) as u64);
    value
}

#[inline(always)]
pub fn Binary128Type(r#type: &Type) -> bool {
    r#type.unqualified_type().layout_flags.binary128()
}

#[inline(always)]
pub fn FloatingValue<'a>(
    r#type: &'a Type,
    floating: LongDouble,
) -> Result<ConstValueDraft<'a>, BadAlloc> {
    if Binary128Type(r#type) {
        return Binary128FromHost(Some(r#type), floating);
    }
    let mut value = ConstValueDraft::zero();
    value.kind = ValueKind::Floating;
    value.set_type(Some(r#type));
    value.set_floating(ConstFloating { value: floating });
    Ok(value)
}

#[inline(always)]
pub fn Binary128Value<'a>(r#type: Option<&'a Type>, low: u64, high: u64) -> ConstValueDraft<'a> {
    let mut value = ConstValueDraft::zero();
    value.kind = ValueKind::Binary128;
    value.set_type(r#type);
    value.set_bits(low);
    value.set_high_bits(high);
    value
}
