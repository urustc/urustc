//! What the lowering's vocabulary is in the shared LowIR model: its
//! operations, types, object classes and literals.
//!
//! A literal's record depends on where the text would print it, because
//! the LowIR reader decides a number's width and kind from the type it is
//! parsed against ([`Ctx`]). The records here are what that reader makes
//! of the text [`crate::lowered::text`] writes, so both ways compile one
//! program.

use crate::configuration::Platform;
use crate::lowered::{BinOp, Classes, ConvOp, Element, Lit, LitKind, Pred, Ty, UnOp};
use urc_lowir::ir_symbol_model_h::{AggregateElement, AggregateShape};
use urc_lowir::lowir_instruction_h::Literal;
use urc_lowir::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, EB_INTEGER, EB_NONE, EB_SSE, EB_SSEUP, IF_EXACT,
    IF_NO_WRAP, OC_MEMORY, OC_SSE256, OC_SSE512, OC_STATED, Type, TypeKind, UnaryOp, ValueKind,
};

pub fn unary(op: UnOp) -> u8 {
    let op = match op {
        UnOp::Neg => UnaryOp::Neg,
        UnOp::Not => UnaryOp::Not,
        UnOp::BitNot => UnaryOp::BitNot,
        UnOp::Ctz => UnaryOp::CountTrailingZeros,
        UnOp::Clz => UnaryOp::CountLeadingZeros,
        UnOp::Bswap => UnaryOp::ByteSwap,
        UnOp::Sqrt => UnaryOp::Sqrt,
        UnOp::Floor => UnaryOp::Floor,
        UnOp::Ceil => UnaryOp::Ceil,
        UnOp::Truncate => UnaryOp::Truncate,
        UnOp::Nearest => UnaryOp::Nearest,
    };
    op.0
}

/// An operation and the flags of its instruction.
pub fn binary(op: BinOp) -> (u8, u8) {
    let op = match op {
        BinOp::Add => BinaryOp::Add,
        BinOp::Sub => BinaryOp::Sub,
        BinOp::Mul => BinaryOp::Mul,
        BinOp::Div => BinaryOp::Div,
        BinOp::Mod => BinaryOp::Mod,
        BinOp::UDiv => BinaryOp::UDiv,
        BinOp::UMod => BinaryOp::UMod,
        BinOp::And => BinaryOp::And,
        BinOp::Or => BinaryOp::Or,
        BinOp::Xor => BinaryOp::Xor,
        BinOp::Shl => BinaryOp::Shl,
        BinOp::Shr => BinaryOp::Shr,
        BinOp::UShr => BinaryOp::UShr,
        BinOp::AddNoWrap => return (BinaryOp::Add.0, IF_NO_WRAP.0),
        BinOp::SubNoWrap => return (BinaryOp::Sub.0, IF_NO_WRAP.0),
        BinOp::MulNoWrap => return (BinaryOp::Mul.0, IF_NO_WRAP.0),
        BinOp::DivExact => return (BinaryOp::Div.0, IF_EXACT.0),
        BinOp::ShrExact => return (BinaryOp::Shr.0, IF_EXACT.0),
    };
    (op.0, 0)
}

pub fn compare(pred: Pred) -> u8 {
    let pred = match pred {
        Pred::Eq => ComparePredicate::Eq,
        Pred::Ne => ComparePredicate::Ne,
        Pred::Lt => ComparePredicate::Lt,
        Pred::Le => ComparePredicate::Le,
        Pred::Gt => ComparePredicate::Gt,
        Pred::Ge => ComparePredicate::Ge,
        Pred::Ult => ComparePredicate::Ult,
        Pred::Ule => ComparePredicate::Ule,
        Pred::Ugt => ComparePredicate::Ugt,
        Pred::Uge => ComparePredicate::Uge,
    };
    pred.0
}

/// A conversion's operation and the instruction's flags: `trunc exact`
/// is a truncation flagged exact.
pub fn convert(op: ConvOp) -> (u8, u8) {
    let op = match op {
        ConvOp::Sext => ConvertOp::SExt,
        ConvOp::Zext => ConvertOp::ZExt,
        ConvOp::Trunc => ConvertOp::Trunc,
        ConvOp::SiToFp => ConvertOp::SIToFP,
        ConvOp::UiToFp => ConvertOp::UIToFP,
        ConvOp::FpToSi => ConvertOp::FPToSI,
        ConvOp::FpToUi => ConvertOp::FPToUI,
        ConvOp::FpExt => ConvertOp::FPExt,
        ConvOp::FpTrunc => ConvertOp::FPTrunc,
        ConvOp::TruncExact => return (ConvertOp::Trunc.0, IF_EXACT.0),
    };
    (op.0, 0)
}

/// The kind of scalar `ty`. An object's type needs its layout
/// ([`object`]). The verifier rejects the bare kind here.
pub fn kind(ty: Ty) -> TypeKind {
    match ty {
        Ty::Void => TypeKind::Void,
        Ty::I1 => TypeKind::I1,
        Ty::I8 => TypeKind::I8,
        Ty::U8 => TypeKind::U8,
        Ty::I16 => TypeKind::I16,
        Ty::U16 => TypeKind::U16,
        Ty::I32 => TypeKind::I32,
        Ty::U32 => TypeKind::U32,
        Ty::I64 => TypeKind::I64,
        Ty::I128 => TypeKind::I128,
        Ty::F32 => TypeKind::F32,
        Ty::F64 => TypeKind::F64,
        Ty::Ptr => TypeKind::Ptr,
        Ty::Obj => TypeKind::Obj,
        Ty::V128 => TypeKind::V128,
    }
}

/// The type of scalar `ty` on platform `on`, which a pointer's width follows.
#[inline]
pub fn scalar(ty: Ty, on: Platform) -> Type {
    match ty {
        Ty::Ptr => Type::pointer(on.word() as u32),
        _ => Type(u64::from(kind(ty).0)),
    }
}

/// `obj<SIZExALIGN>`.
#[inline]
pub fn object((size, align): (u64, u32)) -> Type {
    Type::object(size, align.trailing_zeros())
}

/// The `classes=` byte of a parameter's or result's `classes`: zero when
/// none are stated.
pub fn classes(classes: Classes) -> u8 {
    if classes.shaped().is_some() {
        return 0;
    }
    match classes {
        Classes::UNSTATED => 0,
        Classes::MEMORY => MEMORY,
        Classes::SSE256 => OC_SSE256.0,
        Classes::SSE512 => OC_SSE512.0,
        Classes(bits) => {
            let class = |nibble: u16| match (nibble & 0xf) as u8 {
                Classes::INTEGER => EB_INTEGER.0,
                Classes::SSE => EB_SSE.0,
                Classes::SSEUP => EB_SSEUP.0,
                _ => EB_NONE.0,
            };
            OC_STATED.0 | class(bits) | class(bits >> Classes::SLOT) << 2
        }
    }
}

/// The `shape=` of `classes`: none unless they are an AArch64 object's.
pub fn shape(classes: Classes) -> AggregateShape {
    let Some((element, count)) = classes.shaped() else {
        return AggregateShape::default();
    };
    AggregateShape {
        count: u16::from(count),
        element: match element {
            Element::Mixed => AggregateElement::Mixed,
            Element::F16 => AggregateElement::F16,
            Element::F32 => AggregateElement::F32,
            Element::F64 => AggregateElement::F64,
            Element::F128 => AggregateElement::F128,
            Element::V128 => AggregateElement::Vector128,
        },
        reserved: 0,
    }
}

const MEMORY: u8 = OC_STATED.0 | OC_MEMORY.0;

/// The `classes=` byte of a variadic call's object argument, which
/// states `memory` where a parameter states nothing.
pub fn tail_classes(of: Classes) -> u8 {
    match of {
        Classes::UNSTATED => MEMORY,
        of => classes(of),
    }
}

/// The type a literal is read against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ctx {
    /// An integer type below `i128`, `ptr` or an object: 64 bits, sign
    /// extended.
    Word,
    /// `i128`, or no type (a call argument, an `index` offset): all 128
    /// bits.
    Wide,
    F32,
    F64,
}

impl Ctx {
    pub fn of(ty: Ty) -> Ctx {
        match ty {
            Ty::F32 => Ctx::F32,
            Ty::F64 => Ctx::F64,
            Ty::I128 | Ty::Void => Ctx::Wide,
            _ => Ctx::Word,
        }
    }
}

/// A literal's record: its value kind, its float kind and its bits.
pub type Encoded = (ValueKind, TypeKind, Literal);

/// The record of integer `bits` read against `ctx`.
pub fn integer(bits: u128, ctx: Ctx) -> Encoded {
    let low = bits as u64;
    match ctx {
        Ctx::Word => {
            let high = if low >> 63 != 0 { u64::MAX } else { 0 };
            (ValueKind::Integer, TypeKind::Void, Literal { low, high })
        }
        Ctx::Wide => {
            let high = (bits >> 64) as u64;
            (ValueKind::Integer, TypeKind::Void, Literal { low, high })
        }
        // An integer in a float's place is that float: the number as a
        // signed 128-bit value, rounded once.
        Ctx::F32 => float32((bits as i128) as f32),
        Ctx::F64 => float64((bits as i128) as f64),
    }
}

fn float32(value: f32) -> Encoded {
    let low = u64::from(value.to_bits());
    (ValueKind::Float, TypeKind::F32, Literal { low, high: 0 })
}

fn float64(value: f64) -> Encoded {
    let low = value.to_bits();
    (ValueKind::Float, TypeKind::F64, Literal { low, high: 0 })
}

/// The value the text spells for float literal `lit`: its `f64` value,
/// a NaN as the one quiet NaN `nan` reads as.
fn spelled(lit: Lit) -> f64 {
    let bits = lit.bits.get();
    let value = match lit.kind {
        LitKind::F32 => f64::from(f32::from_bits(bits as u32)),
        _ => f64::from_bits(bits as u64),
    };
    if value.is_nan() { f64::NAN } else { value }
}

/// The record of literal `lit` read against `ctx`.
pub fn literal(lit: Lit, ctx: Ctx) -> Encoded {
    if lit.kind == LitKind::Int {
        return integer(lit.bits.get(), ctx);
    }
    let value = spelled(lit);
    match ctx {
        Ctx::F32 => float32(narrowed(lit, value)),
        // A float read against no type is an `f64`.
        _ => float64(value),
    }
}

/// `value`, the spelling of `lit`, read as an `f32`: the literal's own
/// bits when it is one; an `f64` literal's decimal spelling rounded
/// once, as the reader's `strtof` rounds it.
fn narrowed(lit: Lit, value: f64) -> f32 {
    if value.is_nan() {
        return f32::NAN;
    }
    match lit.kind {
        LitKind::F32 => f32::from_bits(lit.bits.get() as u32),
        _ if value.is_infinite() => value as f32,
        _ => format!("{value:.17e}").parse().unwrap_or(value as f32),
    }
}

/// The record a call's literal argument becomes when its parameter is
/// the float type `ctx` and the argument was read against no type: the
/// reader converts the value it read (an `f64`, or a 128-bit integer).
pub fn float_argument((kind, float_kind, bits): Encoded, ctx: Ctx) -> Encoded {
    let wanted = match ctx {
        Ctx::F32 => TypeKind::F32,
        Ctx::F64 => TypeKind::F64,
        _ => return (kind, float_kind, bits),
    };
    if kind == ValueKind::Integer {
        let value = (u128::from(bits.high) << 64 | u128::from(bits.low)) as i128;
        return match ctx {
            Ctx::F32 => float32(value as f32),
            _ => float64(value as f64),
        };
    }
    if kind != ValueKind::Float || float_kind == wanted {
        return (kind, float_kind, bits);
    }
    match ctx {
        Ctx::F32 => float32(f64::from_bits(bits.low) as f32),
        _ => float64(f64::from(f32::from_bits(bits.low as u32))),
    }
}

#[cfg(test)]
mod tests {
    use super::{Ctx, classes, float_argument, integer, literal, object, tail_classes};
    use crate::lowered::{Classes, Lit, LitKind};
    use crate::types::Bits;
    use urc_lowir::lowir_types_h::{TypeKind, ValueKind};

    #[test]
    fn object_words_store_the_alignment_logarithm() {
        assert_eq!(object((16, 8)).0, 0x10_030f);
        assert_eq!(object((32, 32)).0, 15 | 5 << 8 | 32 << 16);
        assert_eq!(object((1, 1)).0, 15 | 1 << 16);
    }

    #[test]
    fn classes_use_the_library_numbers() {
        assert_eq!(classes(Classes::UNSTATED), 0);
        assert_eq!(tail_classes(Classes::UNSTATED), 144);
        assert_eq!(classes(Classes::MEMORY), 144);
        assert_eq!(classes(Classes::of(&[Classes::INTEGER])), 129);
        assert_eq!(classes(Classes::of(&[Classes::SSE, Classes::INTEGER])), 134);
        assert_eq!(classes(Classes::of(&[Classes::INTEGER, Classes::SSE])), 137);
        assert_eq!(classes(Classes::of(&[Classes::SSE, Classes::SSEUP])), 142);
        assert_eq!(classes(Classes::of(&[0, Classes::INTEGER])), 132);
    }

    #[test]
    fn integers_follow_their_context() {
        let all = u128::from(u64::MAX);
        assert_eq!(integer(all, Ctx::Word).2.high, u64::MAX);
        assert_eq!(integer(all, Ctx::Wide).2.high, 0);
        let (kind, _, bits) = integer(7, Ctx::Word);
        assert_eq!((kind, bits.low, bits.high), (ValueKind::Integer, 7, 0));
        let (kind, float_kind, bits) = integer(1, Ctx::F64);
        assert_eq!(
            (kind, float_kind, bits.low),
            (ValueKind::Float, TypeKind::F64, 1.0f64.to_bits())
        );
        let (kind, float_kind, bits) = integer(u128::MAX, Ctx::F32);
        assert_eq!(
            (kind, float_kind, bits.low),
            (
                ValueKind::Float,
                TypeKind::F32,
                u64::from((-1.0f32).to_bits())
            )
        );
    }

    #[test]
    fn floats_follow_their_context() {
        let lit = |bits: u128, kind| Lit {
            bits: Bits::new(bits),
            kind,
        };
        let half = lit(u128::from(0.5f32.to_bits()), LitKind::F32);
        assert_eq!(literal(half, Ctx::F32).2.low, u64::from(0.5f32.to_bits()));
        assert_eq!(literal(half, Ctx::F64).2.low, 0.5f64.to_bits());
        assert_eq!(literal(half, Ctx::Wide).1, TypeKind::F64);
        // A NaN's sign and payload do not survive the text.
        let nan = lit(u128::from(0xffc0_1234u32), LitKind::F32);
        assert_eq!(literal(nan, Ctx::F32).2.low, 0x7fc0_0000);
        assert_eq!(literal(nan, Ctx::F64).2.low, 0x7ff8_0000_0000_0000);
        let negative_zero = lit(u128::from((-0.0f64).to_bits()), LitKind::F64);
        assert_eq!(literal(negative_zero, Ctx::F64).2.low, 1 << 63);
        // A double between two floats rounds once, from its decimal.
        let tie = lit(
            u128::from((1.0f64 + 2f64.powi(-24)).to_bits()),
            LitKind::F64,
        );
        assert_eq!(
            literal(tie, Ctx::F32).2.low,
            u64::from((1.0f32 + f32::EPSILON).to_bits())
        );
        // A call's argument was read as a double, then narrowed.
        let read = literal(tie, Ctx::Wide);
        assert_eq!(
            float_argument(read, Ctx::F32).2.low,
            u64::from(1.0f32.to_bits())
        );
        assert_eq!(
            float_argument(integer(3, Ctx::Wide), Ctx::F64).2.low,
            3.0f64.to_bits()
        );
        assert_eq!(
            float_argument(integer(3, Ctx::Wide), Ctx::Word).0,
            ValueKind::Integer
        );
    }
}
