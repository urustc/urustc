//! The library's numbers for the LowIR vocabulary (`lowir_c_vocabulary.h`)
//! and the encodings of types, object classes and literals.
//!
//! A literal's record depends on where the text would print it, because
//! the backend's reader decides a number's width and kind from the type
//! it is parsed against ([`Ctx`]); the records here are what that reader
//! makes of the text [`crate::lowered::text`] writes, so both transports
//! compile one program.

use super::records::Literal;
use crate::lowered::{BinOp, Classes, ConvOp, Lit, LitKind, Pred, Ty, UnOp, VecOp};

/// `CPPGM_VALUE_*`.
pub const TEMP: u8 = 1;
pub const SLOT: u8 = 2;
pub const SYMBOL: u8 = 3;
pub const BLOCK: u8 = 4;
pub const INTEGER: u8 = 5;
pub const FLOAT: u8 = 6;

/// `CPPGM_OP_*`.
pub mod op {
    pub const COPY: u8 = 1;
    pub const ADDR: u8 = 3;
    pub const LOAD: u8 = 4;
    pub const ATOMIC_LOAD: u8 = 5;
    pub const INDEX: u8 = 6;
    pub const UNARY: u8 = 7;
    pub const BINARY: u8 = 8;
    pub const COMPARE: u8 = 9;
    pub const VECTOR: u8 = 12;
    pub const CONVERT: u8 = 11;
    pub const ATOMIC_ADD_FETCH: u8 = 13;
    pub const ATOMIC_EXCHANGE: u8 = 14;
    pub const ATOMIC_COMPARE_EXCHANGE: u8 = 15;
    pub const VA_ARG: u8 = 16;
    pub const CALL: u8 = 21;
    pub const EXCEPTION: u8 = 22;
    pub const ASM: u8 = 24;
    pub const STORE: u8 = 25;
    pub const ATOMIC_STORE: u8 = 26;
    pub const VA_START: u8 = 29;
    pub const COPY_OBJECT: u8 = 32;
    pub const EH_TRY: u8 = 34;
    pub const EH_CLEANUP: u8 = 35;
    pub const EH_CATCH_ALL: u8 = 38;
    pub const EH_END: u8 = 39;
    pub const JUMP: u8 = 42;
    pub const BRANCH: u8 = 43;
    pub const RETURN: u8 = 46;
    pub const UNREACHABLE: u8 = 47;
}

/// `CPPGM_FLAG_*`.
pub const FLAG_VOLATILE: u8 = 1;
pub const FLAG_SIGNATURE: u8 = 2;
pub const FLAG_SELECTOR: u8 = 8;
pub const FLAG_EXACT: u8 = 16;
pub const FLAG_NONNULL: u8 = 128;

/// `CPPGM_UNARY_*`.
pub fn unary(op: UnOp) -> u8 {
    match op {
        UnOp::Neg => 0,
        UnOp::Not => 1,
        UnOp::BitNot => 2,
        UnOp::Ctz => 4,
        UnOp::Clz => 5,
    }
}

/// `CPPGM_BINARY_*`.
pub fn binary(op: BinOp) -> u8 {
    match op {
        BinOp::Add => 0,
        BinOp::Sub => 1,
        BinOp::Mul => 2,
        BinOp::Div => 3,
        BinOp::Mod => 4,
        BinOp::UDiv => 5,
        BinOp::UMod => 6,
        BinOp::And => 7,
        BinOp::Or => 8,
        BinOp::Xor => 9,
        BinOp::Shl => 10,
        BinOp::Shr => 11,
        BinOp::UShr => 12,
    }
}

/// `CPPGM_CMP_*`.
pub fn compare(pred: Pred) -> u8 {
    match pred {
        Pred::Eq => 0,
        Pred::Ne => 1,
        Pred::Lt => 2,
        Pred::Le => 3,
        Pred::Gt => 4,
        Pred::Ge => 5,
        Pred::Ult => 6,
        Pred::Ule => 7,
        Pred::Ugt => 8,
        Pred::Uge => 9,
    }
}

/// `CPPGM_CONVERT_*` and the instruction's flags: `trunc exact` is a
/// truncation flagged exact.
pub fn convert(op: ConvOp) -> (u8, u8) {
    match op {
        ConvOp::Sext => (0, 0),
        ConvOp::Zext => (1, 0),
        ConvOp::Trunc => (2, 0),
        ConvOp::SiToFp => (3, 0),
        ConvOp::UiToFp => (4, 0),
        ConvOp::FpToSi => (5, 0),
        ConvOp::FpToUi => (6, 0),
        ConvOp::FpExt => (7, 0),
        ConvOp::FpTrunc => (8, 0),
        ConvOp::TruncExact => (2, FLAG_EXACT),
    }
}

/// `CPPGM_BINDING_*`.
pub const BINDING_INTERNAL: u32 = 1;
pub const BINDING_WEAK: u32 = 3;
/// `CPPGM_STORAGE_READONLY`.
pub const STORAGE_READONLY: u32 = 1;
/// `CPPGM_KEY_*` and the values stated for them.
pub const KEY_SECTION: u32 = 9;
pub const KEY_ROLE: u32 = 10;
pub const KEY_LINKAGE: u32 = 11;
pub const KEY_OBJECT: u32 = 13;
/// The yes-valued keys of what a definition's attributes ask.
pub const KEY_FORCE_INLINE: u32 = 18;
pub const KEY_INLINE_HINT: u32 = 19;
pub const KEY_NO_INLINE: u32 = 20;
pub const KEY_COLD: u32 = 22;
pub const ROLE_ENTRY: u32 = 1;
pub const LINKAGE_DEFAULT: u32 = 0;
pub const LINKAGE_C: u32 = 1;
/// `CPPGM_PASS_INDIRECT_RESULT`, `CPPGM_ALIAS_NOALIAS` and
/// `CPPGM_ALIAS_EXCLUSIVE_RESULT`: what a pointer parameter points to.
pub const PASS_RESULT: u8 = 1;
pub const ALIAS_NONE: u8 = 1;
pub const ALIAS_RESULT: u8 = 2;
/// `CPPGM_ARITY_VARIADIC`, `CPPGM_UNWIND_NO`, `CPPGM_RETURN_NORETURN` and
/// `CPPGM_RETURN_NONNULL`.
pub const ARITY_VARIADIC: u8 = 1;
pub const UNWIND_NO: u8 = 1;
pub const RETURN_NORETURN: u8 = 1;
pub const RETURN_NONNULL: u8 = 2;
/// `CPPGM_DATA_*`.
pub const DATA_SCALAR: u32 = 0;
pub const DATA_ADDRESS: u32 = 1;
pub const DATA_ZERO: u32 = 2;

/// `ptr`'s type word: the kind alone (a native pointer states no size).
pub const PTR: u64 = 13;
/// `v128`'s type word.
pub const V128: u64 = 14;

/// The type word of scalar `ty`. An object's word needs its layout
/// ([`object`]); the bare kind here is one the library rejects.
pub fn scalar(ty: Ty) -> u64 {
    match ty {
        Ty::Void => 0,
        Ty::I1 => 1,
        Ty::I8 => 2,
        Ty::U8 => 3,
        Ty::I16 => 4,
        Ty::U16 => 5,
        Ty::I32 => 6,
        Ty::U32 => 7,
        Ty::I64 => 8,
        Ty::I128 => 9,
        Ty::F32 => 10,
        Ty::F64 => 11,
        Ty::Ptr => PTR,
        Ty::Obj => 15,
        Ty::V128 => V128,
    }
}

/// The library's number of vector operation `op` (its `VectorOp`).
pub fn vector(op: VecOp) -> u8 {
    match op {
        VecOp::Add(size) => 52 + size,
        VecOp::Sub(size) => 56 + size,
        VecOp::And => 92,
        VecOp::Or => 94,
        VecOp::Xor => 95,
        VecOp::Eq(size) => 96 + size,
        VecOp::Gt(size) => 100 + size,
        VecOp::SignBits => 201,
        VecOp::Word => 209,
        VecOp::Halves => 119,
    }
}

/// The type word of `obj<SIZExALIGN>`: the alignment's logarithm in its
/// second byte, the size above.
pub fn object((size, align): (u64, u32)) -> u64 {
    15 | u64::from(align.trailing_zeros()) << 8 | size << 16
}

/// `CPPGM_CLASSES_MEMORY`.
const MEMORY: u8 = 144;

/// The `classes=` byte of a parameter's or result's `classes`: zero when
/// none are stated.
pub fn classes(classes: Classes) -> u8 {
    match classes {
        Classes::UNSTATED => 0,
        Classes::MEMORY => MEMORY,
        Classes::SSE256 => 131,
        Classes::SSE512 => 135,
        Classes(bits) => {
            // An eightbyte's class: integer, SSE, none and SSEUP.
            let class = |nibble: u16| match (nibble & 0xf) as u8 {
                Classes::INTEGER => 1,
                Classes::SSE => 2,
                Classes::SSEUP => 3,
                _ => 0,
            };
            128 | class(bits) | class(bits >> Classes::SLOT) << 2
        }
    }
}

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
pub type Encoded = (u8, u8, Literal);

const F32_KIND: u8 = 10;
const F64_KIND: u8 = 11;

/// The record of integer `bits` read against `ctx`.
pub fn integer(bits: u128, ctx: Ctx) -> Encoded {
    let low = bits as u64;
    match ctx {
        Ctx::Word => {
            let high = if low >> 63 != 0 { u64::MAX } else { 0 };
            (INTEGER, 0, Literal { low, high })
        }
        Ctx::Wide => {
            let high = (bits >> 64) as u64;
            (INTEGER, 0, Literal { low, high })
        }
        // An integer in a float's place is that float: the number as a
        // signed 128-bit value, rounded once.
        Ctx::F32 => float32((bits as i128) as f32),
        Ctx::F64 => float64((bits as i128) as f64),
    }
}

fn float32(value: f32) -> Encoded {
    let low = u64::from(value.to_bits());
    (FLOAT, F32_KIND, Literal { low, high: 0 })
}

fn float64(value: f64) -> Encoded {
    let low = value.to_bits();
    (FLOAT, F64_KIND, Literal { low, high: 0 })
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
        Ctx::F32 => F32_KIND,
        Ctx::F64 => F64_KIND,
        _ => return (kind, float_kind, bits),
    };
    if kind == INTEGER {
        let value = (u128::from(bits.high) << 64 | u128::from(bits.low)) as i128;
        return match ctx {
            Ctx::F32 => float32(value as f32),
            _ => float64(value as f64),
        };
    }
    if kind != FLOAT || float_kind == wanted {
        return (kind, float_kind, bits);
    }
    match ctx {
        Ctx::F32 => float32(f64::from_bits(bits.low) as f32),
        _ => float64(f64::from(f32::from_bits(bits.low as u32))),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Ctx, FLOAT, INTEGER, classes, float_argument, integer, literal, object, tail_classes,
    };
    use crate::lowered::{Classes, Lit, LitKind};
    use crate::types::Bits;

    #[test]
    fn object_words_store_the_alignment_logarithm() {
        assert_eq!(object((16, 8)), 0x10_030f);
        assert_eq!(object((32, 32)), 15 | 5 << 8 | 32 << 16);
        assert_eq!(object((1, 1)), 15 | 1 << 16);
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
        assert_eq!(
            integer(7, Ctx::Word),
            (INTEGER, 0, super::Literal { low: 7, high: 0 })
        );
        let (kind, float_kind, bits) = integer(1, Ctx::F64);
        assert_eq!((kind, float_kind, bits.low), (FLOAT, 11, 1.0f64.to_bits()));
        let (kind, float_kind, bits) = integer(u128::MAX, Ctx::F32);
        assert_eq!(
            (kind, float_kind, bits.low),
            (FLOAT, 10, u64::from((-1.0f32).to_bits()))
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
        assert_eq!(literal(half, Ctx::Wide).1, 11);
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
        assert_eq!(float_argument(integer(3, Ctx::Wide), Ctx::Word).0, INTEGER);
    }
}
