#![forbid(unsafe_code)]
//! Translation of dev/src/sema/integral_arithmetic.cpp.
//! Integer arithmetic consumes scalars and borrowed types. The evaluator's
//! raw constant adapters retain the existing entry points and defer each
//! projection until the source first needs it.
pub use super::constant_evaluator_cpp::{
    HeldAsConstant, HeldAsWideConstant, IsSignedConstant, Representable, WideOf,
};
use super::constant_values_h::WideBits;
use super::entity_records_h::EnumEntity;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::IntegralKind;
use super::semantic_types_h::{Type, TypeKind};
use super::target_model_h::{Target, data_layout};
use super::token_kind_h::TokenKind;
use super::type_table_h::TypeTable;
use crate::compat::node::Must as _;

fn FundamentalKind(r#type: FundamentalType, kind: &mut IntegralKind) -> bool {
    *kind = match r#type {
        FundamentalType::Bool => IntegralKind::new(1, false, true, false),
        FundamentalType::Char | FundamentalType::SignedChar => {
            IntegralKind::new(8, true, false, false)
        }
        FundamentalType::UnsignedChar | FundamentalType::Char8T => {
            IntegralKind::new(8, false, false, false)
        }
        FundamentalType::ShortInt => IntegralKind::new(16, true, false, false),
        FundamentalType::UnsignedShortInt | FundamentalType::Char16T => {
            IntegralKind::new(16, false, false, false)
        }
        FundamentalType::Int | FundamentalType::WcharT => IntegralKind::new(32, true, false, false),
        FundamentalType::UnsignedInt | FundamentalType::Char32T => {
            IntegralKind::new(32, false, false, false)
        }
        FundamentalType::LongInt | FundamentalType::LongLongInt => {
            IntegralKind::new(64, true, false, false)
        }
        FundamentalType::UnsignedLongInt | FundamentalType::UnsignedLongLongInt => {
            IntegralKind::new(64, false, false, false)
        }
        FundamentalType::Int128 => IntegralKind::new(128, true, false, false),
        FundamentalType::UnsignedInt128 => IntegralKind::new(128, false, false, false),
        _ => return false,
    };
    true
}

fn Rank(r#type: FundamentalType) -> u32 {
    match r#type {
        FundamentalType::Int | FundamentalType::UnsignedInt => 1,
        FundamentalType::LongInt | FundamentalType::UnsignedLongInt => 2,
        FundamentalType::Int128 | FundamentalType::UnsignedInt128 => 4,
        _ => 3,
    }
}

fn UnsignedOf(r#type: FundamentalType) -> FundamentalType {
    match r#type {
        FundamentalType::Int => FundamentalType::UnsignedInt,
        FundamentalType::LongInt => FundamentalType::UnsignedLongInt,
        FundamentalType::LongLongInt => FundamentalType::UnsignedLongLongInt,
        FundamentalType::Int128 => FundamentalType::UnsignedInt128,
        _ => r#type,
    }
}

pub fn IntegralKindOf(mut r#type: &Type, kind: &mut IntegralKind) -> bool {
    r#type = r#type.unqualified_type();
    if let Some(entity) = r#type.enum_entity() {
        match entity.underlying.get() {
            None => return false,
            Some(underlying) => r#type = underlying,
        }
    }
    if r#type.kind != TypeKind::Fundamental {
        if r#type.kind != TypeKind::BitInt {
            return false;
        }
        *kind = IntegralKind::new(
            r#type.bound as u32,
            r#type.fundamental == FundamentalType::Int,
            false,
            true,
        );
        return true;
    }
    if !FundamentalKind(r#type.fundamental, kind) {
        return false;
    }
    if r#type.fundamental == FundamentalType::LongInt
        || r#type.fundamental == FundamentalType::UnsignedLongInt
    {
        kind.bits = u32::from(data_layout(r#type.layout_flags.target()).long_bytes) * 8;
    }
    kind.is_signed = kind.is_signed
        && !r#type.layout_flags.plain_char_unsigned()
        && !(r#type.fundamental == FundamentalType::WcharT
            && r#type.layout_flags.target() == Target::AArch64Linux);
    true
}

pub fn IsIntegralType(r#type: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    {
        let r#type = r#type.unqualified_type();
        if r#type.kind == TypeKind::Fundamental {
            FundamentalKind(r#type.fundamental, &mut kind)
        } else {
            r#type.kind == TypeKind::BitInt
        }
    }
}

pub fn IsWideIntegral(r#type: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(r#type, &mut kind) && kind.bits > 64
}

pub fn BitIntStorage(r#type: &Type) -> FundamentalType {
    let (fundamental, width) = (r#type.fundamental, r#type.bound);
    let sign = fundamental == FundamentalType::Int;
    if width <= 8 {
        return if sign {
            FundamentalType::SignedChar
        } else {
            FundamentalType::UnsignedChar
        };
    }
    if width <= 16 {
        return if sign {
            FundamentalType::ShortInt
        } else {
            FundamentalType::UnsignedShortInt
        };
    }
    if width <= 32 {
        return fundamental;
    }
    if width <= 64 {
        return if sign {
            FundamentalType::LongLongInt
        } else {
            FundamentalType::UnsignedLongLongInt
        };
    }
    if sign {
        FundamentalType::Int128
    } else {
        FundamentalType::UnsignedInt128
    }
}

#[inline(always)]
pub(super) fn wide_constant_fits(
    bits: impl Fn() -> u64,
    to: IntegralKind,
    is_signed: impl FnOnce() -> bool,
) -> bool {
    if to.bits <= 64 {
        return true;
    }
    let negative = is_signed() && (bits() as i64) < 0;
    if to.is_signed {
        negative || (bits() >> 63) == 0
    } else {
        !negative
    }
}

pub fn IsScopedEnumeration(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    r#type
        .enum_entity()
        .is_some_and(|entity| entity.scoped.get())
}

#[inline(always)]
pub(super) fn is_signed_integral_type(ty: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(ty, &mut kind) && kind.is_signed
}

pub fn IsSignedType(r#type: Option<&Type>) -> bool {
    r#type.is_some_and(is_signed_integral_type)
}

pub fn ConvertIntegral(bits: u64, to: IntegralKind) -> u64 {
    if to.bits == 1 && to.is_bool {
        return u64::from(bits != 0);
    }
    if to.bits >= 64 {
        return bits;
    }
    let mask = (1u64 << to.bits) - 1;
    let mut value = bits & mask;
    if to.is_signed && (value >> (to.bits - 1)) != 0 {
        value |= !mask;
    }
    value
}

#[inline(always)]
pub(super) fn constant_is_representable(
    bits: impl Fn() -> u64,
    from_signed: bool,
    to: IntegralKind,
) -> bool {
    let negative = from_signed && (bits() as i64) < 0;
    if to.bits == 1 {
        return bits() <= 1;
    }
    if !to.is_signed {
        if negative {
            return false;
        }
        return to.bits >= 64 || bits() <= ((1u64 << to.bits) - 1);
    }
    if to.bits > 64 {
        return true;
    }
    if !negative && !from_signed && (bits() >> 63) != 0 {
        return false;
    }
    if to.bits == 64 {
        return true;
    }
    let low = -(1i64 << (to.bits - 1));
    let high = (1i64 << (to.bits - 1)) - 1;
    let signed_value = bits() as i64;
    signed_value >= low && signed_value <= high
}

fn Minimum(bits: u32) -> i64 {
    if bits == 64 {
        i64::MIN
    } else {
        1i64.wrapping_shl(bits - 1).wrapping_neg()
    }
}
fn Maximum(bits: u32) -> i64 {
    if bits == 64 {
        i64::MAX
    } else {
        1i64.wrapping_shl(bits - 1).wrapping_sub(1)
    }
}

#[inline(never)]
pub fn IntegralOperation(
    op: TokenKind,
    kind: IntegralKind,
    mut a: u64,
    mut b: u64,
    out: &mut u64,
) -> bool {
    a = ConvertIntegral(a, kind);
    b = ConvertIntegral(b, kind);
    let mut result = 0i64;
    let mut overflow = false;
    match op {
        TokenKind::OP_PLUS => {
            (result, overflow) = (a as i64).overflowing_add(b as i64);
            *out = a.wrapping_add(b);
        }
        TokenKind::OP_MINUS => {
            (result, overflow) = (a as i64).overflowing_sub(b as i64);
            *out = a.wrapping_sub(b);
        }
        TokenKind::OP_STAR => {
            (result, overflow) = (a as i64).overflowing_mul(b as i64);
            *out = a.wrapping_mul(b);
        }
        TokenKind::OP_DIV | TokenKind::OP_MOD => {
            *out = 0;
            if b == 0 {
                return false;
            }
            if kind.is_signed {
                let (sa, sb) = (a as i64, b as i64);
                if sa == Minimum(kind.bits) && sb == -1 {
                    return false;
                }
                *out = (if op == TokenKind::OP_DIV {
                    sa / sb
                } else {
                    sa % sb
                }) as u64;
            } else {
                *out = if op == TokenKind::OP_DIV {
                    a / b
                } else {
                    a % b
                };
            }
        }
        TokenKind::OP_AMP => *out = a & b,
        TokenKind::OP_BOR => *out = a | b,
        TokenKind::OP_XOR => *out = a ^ b,
        _ => {
            *out = 0;
            return false;
        }
    }
    let additive =
        op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS || op == TokenKind::OP_STAR;
    if kind.is_signed
        && additive
        && (overflow || result < Minimum(kind.bits) || result > Maximum(kind.bits))
    {
        *out = ConvertIntegral(*out, kind);
        return false;
    }
    *out = ConvertIntegral(*out, kind);
    true
}

pub fn IntegralShift(
    op: TokenKind,
    kind: IntegralKind,
    a: u64,
    count_kind: IntegralKind,
    mut count: u64,
    out: &mut u64,
    legacy_c: bool,
) -> bool {
    let bits = ConvertIntegral(a, kind);
    count = ConvertIntegral(count, count_kind);
    *out = 0;
    if (count_kind.is_signed && (count as i64) < 0) || count >= u64::from(kind.bits) {
        return false;
    }
    if op == TokenKind::OP_RSHIFT {
        *out = if kind.is_signed {
            (bits as i64).wrapping_shr(count as u32) as u64
        } else {
            bits.wrapping_shr(count as u32)
        };
        return true;
    }
    // The frozen one-word evaluator can supply a wider kind in types mode.
    // Its host instruction masks the count for this 64-bit operation.
    *out = ConvertIntegral(bits.wrapping_shl(count as u32), kind);
    if kind.is_signed && !legacy_c {
        let discarded = 64u32
            .wrapping_sub(kind.bits - u32::from(kind.is_bit_precise))
            .wrapping_add(count as u32);
        if (bits as i64) < 0
            || (count != 0
                && if discarded >= 64 {
                    bits != 0
                } else {
                    bits > (u64::MAX >> discarded)
                })
        {
            return false;
        }
    }
    true
}

pub fn IntegralCompare(op: TokenKind, is_signed: bool, a: u64, b: u64) -> bool {
    let less = if is_signed {
        (a as i64) < (b as i64)
    } else {
        a < b
    };
    match op {
        TokenKind::OP_EQ => a == b,
        TokenKind::OP_NE => a != b,
        TokenKind::OP_LT => less,
        TokenKind::OP_GT => !less && a != b,
        TokenKind::OP_LE => less || a == b,
        _ => !less,
    }
}

type Wide = u128;
type SignedWide = i128;

pub fn ConvertWideIntegral(value: Wide, kind: IntegralKind) -> Wide {
    if kind.bits == 128 {
        return value;
    }
    let mask = (1u128 << kind.bits) - 1;
    let bits = value & mask;
    if kind.is_signed && (bits >> (kind.bits - 1)) != 0 {
        bits | !mask
    } else {
        bits
    }
}

#[inline(never)]
pub fn WideOperation(op: TokenKind, kind: IntegralKind, a: Wide, b: Wide, out: &mut Wide) -> bool {
    // Rust overflowing operations return the builtin's result and flag together.
    // The source only observes the wide result through the wrapped unsigned out.
    let overflow;
    match op {
        TokenKind::OP_PLUS => {
            let (_, flag) = (a as SignedWide).overflowing_add(b as SignedWide);
            overflow = flag;
            *out = a.wrapping_add(b);
        }
        TokenKind::OP_MINUS => {
            let (_, flag) = (a as SignedWide).overflowing_sub(b as SignedWide);
            overflow = flag;
            *out = a.wrapping_sub(b);
        }
        TokenKind::OP_STAR => {
            let (_, flag) = (a as SignedWide).overflowing_mul(b as SignedWide);
            overflow = flag;
            *out = a.wrapping_mul(b);
        }
        TokenKind::OP_DIV | TokenKind::OP_MOD => {
            *out = 0;
            if b == 0 {
                return false;
            }
            if kind.is_signed {
                let (sa, sb) = (a as SignedWide, b as SignedWide);
                if a == (Wide::MAX << (kind.bits - 1)) && sb == -1 {
                    return false;
                }
                *out = (if op == TokenKind::OP_DIV {
                    sa / sb
                } else {
                    sa % sb
                }) as Wide;
            } else {
                *out = if op == TokenKind::OP_DIV {
                    a / b
                } else {
                    a % b
                };
            }
            return true;
        }
        TokenKind::OP_AMP => {
            *out = a & b;
            return true;
        }
        TokenKind::OP_BOR => {
            *out = a | b;
            return true;
        }
        TokenKind::OP_XOR => {
            *out = a ^ b;
            return true;
        }
        _ => {
            *out = 0;
            return false;
        }
    }
    !kind.is_signed || (!overflow && ConvertWideIntegral(*out, kind) == *out)
}

pub fn WideShift(
    op: TokenKind,
    kind: IntegralKind,
    a: Wide,
    count_kind: IntegralKind,
    mut count: u64,
    out: &mut Wide,
    legacy_c: bool,
) -> bool {
    count = ConvertIntegral(count, count_kind);
    *out = 0;
    if (count_kind.is_signed && (count as i64) < 0) || count >= u64::from(kind.bits) {
        return false;
    }
    if op == TokenKind::OP_RSHIFT {
        *out = if kind.is_signed {
            ((a as SignedWide) >> count) as Wide
        } else {
            a >> count
        };
        return true;
    }
    *out = a << count;
    let discarded = 128 - (kind.bits - u32::from(kind.is_bit_precise)) + count as u32;
    !kind.is_signed
        || legacy_c
        || ((a as SignedWide) >= 0
            && (count == 0
                || if discarded >= 128 {
                    a == 0
                } else {
                    a <= (Wide::MAX >> discarded)
                }))
}

pub fn WideCompare(op: TokenKind, is_signed: bool, a: Wide, b: Wide) -> bool {
    let less = if is_signed {
        (a as SignedWide) < (b as SignedWide)
    } else {
        a < b
    };
    match op {
        TokenKind::OP_EQ => a == b,
        TokenKind::OP_NE => a != b,
        TokenKind::OP_LT => less,
        TokenKind::OP_GT => !less && a != b,
        TokenKind::OP_LE => less || a == b,
        _ => !less,
    }
}

pub fn WideHigh(r#type: Option<&Type>, bits: u64) -> u64 {
    let mut kind = IntegralKind::new(0, false, false, false);
    if !r#type.is_some_and(|r#type| IntegralKindOf(r#type, &mut kind)) || kind.bits <= 64 {
        return 0;
    }
    if kind.is_signed && (bits as i64) < 0 {
        !0u64
    } else {
        0
    }
}

enum TypePick<'a> {
    Existing(&'a Type),
    Fundamental(FundamentalType),
}

fn promoted_pick(mut r#type: &Type) -> TypePick<'_> {
    r#type = r#type.unqualified_type();
    if let Some(entity) = r#type.enum_entity() {
        if entity.scoped.get() {
            return TypePick::Existing(r#type);
        }
        match entity.underlying.get() {
            None => return TypePick::Existing(r#type),
            Some(underlying) => r#type = underlying,
        }
    }
    if r#type.kind != TypeKind::Fundamental {
        return TypePick::Existing(r#type);
    }
    match r#type.fundamental {
        FundamentalType::Bool
        | FundamentalType::Char
        | FundamentalType::SignedChar
        | FundamentalType::UnsignedChar
        | FundamentalType::Char8T
        | FundamentalType::ShortInt
        | FundamentalType::UnsignedShortInt
        | FundamentalType::Char16T => TypePick::Fundamental(FundamentalType::Int),
        FundamentalType::WcharT => {
            TypePick::Fundamental(if r#type.layout_flags.target() == Target::AArch64Linux {
                FundamentalType::UnsignedInt
            } else {
                FundamentalType::Int
            })
        }
        FundamentalType::Char32T => TypePick::Fundamental(FundamentalType::UnsignedInt),
        _ => TypePick::Existing(r#type),
    }
}

pub fn PromotedTypeRef<'g>(types: &TypeTable<'g>, r#type: &'g Type) -> &'g Type {
    match promoted_pick(r#type) {
        TypePick::Existing(ty) => ty,
        TypePick::Fundamental(kind) => types.fundamental_ref(kind).must(),
    }
}

pub fn PromotedType(types: &TypeTable, r#type: &Type) -> *const Type {
    match promoted_pick(r#type) {
        TypePick::Existing(ty) => ty,
        TypePick::Fundamental(kind) => types.fundamental(kind),
    }
}

fn common_pick<'t>(a: &'t Type, b: &'t Type) -> TypePick<'t> {
    if std::ptr::eq(a, b) {
        return TypePick::Existing(a);
    }
    let mut ka = IntegralKind::new(32, true, false, false);
    let mut kb = ka;
    IntegralKindOf(a, &mut ka);
    IntegralKindOf(b, &mut kb);
    let bit_a = a.kind == TypeKind::BitInt;
    let bit_b = b.kind == TypeKind::BitInt;
    if bit_a || bit_b {
        if ka.bits != kb.bits {
            return TypePick::Existing(if ka.bits > kb.bits { a } else { b });
        }
        if ka.is_signed == kb.is_signed {
            return TypePick::Existing(if bit_a { b } else { a });
        }
        if bit_a == bit_b {
            return TypePick::Existing(if ka.is_signed { b } else { a });
        }
        let ordinary = if bit_a { b } else { a };
        return TypePick::Fundamental(UnsignedOf(ordinary.fundamental));
    }
    if ka.is_signed == kb.is_signed {
        return TypePick::Existing(if Rank(a.fundamental) >= Rank(b.fundamental) {
            a
        } else {
            b
        });
    }
    let unsigned_type = if ka.is_signed { b } else { a };
    let signed_type = if ka.is_signed { a } else { b };
    let unsigned_kind = if ka.is_signed { kb } else { ka };
    let signed_kind = if ka.is_signed { ka } else { kb };
    if Rank(unsigned_type.fundamental) >= Rank(signed_type.fundamental) {
        return TypePick::Existing(unsigned_type);
    }
    if signed_kind.bits > unsigned_kind.bits {
        return TypePick::Existing(signed_type);
    }
    TypePick::Fundamental(UnsignedOf(signed_type.fundamental))
}

pub fn CommonTypeRef<'g>(types: &TypeTable<'g>, a: &'g Type, b: &'g Type) -> &'g Type {
    match common_pick(a, b) {
        TypePick::Existing(ty) => ty,
        TypePick::Fundamental(kind) => types.fundamental_ref(kind).must(),
    }
}

#[inline(never)]
pub fn CommonType(types: &TypeTable, a: &Type, b: &Type) -> *const Type {
    match common_pick(a, b) {
        TypePick::Existing(ty) => ty,
        TypePick::Fundamental(kind) => types.fundamental(kind),
    }
}

pub fn SmallestTypeForRef<'g>(types: &TypeTable<'g>, bits: u64, is_signed: bool) -> &'g Type {
    const kCandidates: [FundamentalType; 6] = [
        FundamentalType::Int,
        FundamentalType::UnsignedInt,
        FundamentalType::LongInt,
        FundamentalType::UnsignedLongInt,
        FundamentalType::LongLongInt,
        FundamentalType::UnsignedLongLongInt,
    ];
    let value_type = types
        .fundamental_record(if is_signed {
            FundamentalType::LongLongInt
        } else {
            FundamentalType::UnsignedLongLongInt
        })
        .must();
    for candidate in kCandidates {
        let mut kind = IntegralKind::new(0, false, false, false);
        let record = types.fundamental_record(candidate).must();
        IntegralKindOf(record, &mut kind);
        if constant_is_representable(|| bits, is_signed_integral_type(value_type), kind) {
            return types.fundamental_ref(candidate).must();
        }
    }
    types
        .fundamental_ref(FundamentalType::UnsignedLongLongInt)
        .must()
}

pub fn SmallestTypeFor(types: &TypeTable, bits: u64, is_signed: bool) -> *const Type {
    std::ptr::from_ref(SmallestTypeForRef(types, bits, is_signed))
}

#[inline(always)]
pub(super) fn constant_holds_bits(high: u64, ty: Option<&Type>, low: u64) -> bool {
    high == WideHigh(ty, low)
}

#[inline(always)]
pub(super) fn join_wide_bits(high: u64, low: u64) -> WideBits {
    (WideBits::from(high) << 64) | WideBits::from(low)
}
