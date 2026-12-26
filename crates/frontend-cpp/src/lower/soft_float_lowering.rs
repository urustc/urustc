use super::ir_symbol_model_h::*;
use super::program_lowering_h::{ProgramLowering, SoftFloat};
use crate::ast_expressions_h::WithoutParentheses as Unparenthesized;
use crate::compat::node::{Must as _, Node};
impl ProgramLowering<'_> {
    pub fn soft_float_classes(&self, kind: SoftFloat) -> u8 {
        if !self.object_mode_.get() || kind == SoftFloat::None {
            return 0;
        }
        if describe(self.program_.target()).architecture != Architecture::X86_64 {
            return 0;
        }
        OC_STATED.0
            | EB_SSE.0
            | if kind == SoftFloat::Quad {
                EB_SSEUP.0 << 2
            } else {
                EB_NONE.0
            }
    }
}

use super::conversions_h::IsFloating;
use super::fundamental_type_cpp::FloatingRepresentationForTarget;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::interchange_float_h::{
    InterchangeFormat, RoundInterchangeValue, kBFloat16, kBinary16, kBinary128,
};
use super::lowir_aggregate_shape_h::shape;
use super::lowir_types_h::{Type as IrType, TypeKind as IrKind};
use super::program_lowering_h::{SoftFloatHelper, SoftFloatOf, StaticValue, StaticValueKind};
use super::semantic_types_h::{Type, TypeKind};
use super::target_model_h::{
    Architecture, Target, data_layout, describe, is_aarch64, needs_aggregate_shape,
};
use super::token_kind_h::TokenKind;
use crate::compat::{BadAlloc, long_double::LongDouble};

#[derive(Clone, Copy)]
pub(super) struct Decoded {
    pub negative: bool,
    pub special: bool,
    pub nan: bool,
    pub low: u64,
    pub high: u64,
    pub exponent: i64,
}

pub(super) fn DecodeSoft(kind: SoftFloat, bits: u64, high: u64) -> Decoded {
    let mut out = Decoded {
        negative: false,
        special: false,
        nan: false,
        low: 0,
        high: 0,
        exponent: 0,
    };
    if kind == SoftFloat::BFloat {
        let biased = (bits >> 7) & 0xff;
        out.negative = ((bits >> 15) & 1) != 0;
        out.special = biased == 0xff;
        out.nan = out.special && (bits & 0x7f) != 0;
        out.low = (bits & 0x7f) | if biased != 0 { 0x80 } else { 0 };
        out.exponent = (if biased != 0 { biased } else { 1 }) as i64 - 127 - 7;
        return out;
    }
    if kind == SoftFloat::Half {
        let biased = (bits >> 10) & 0x1f;
        out.negative = ((bits >> 15) & 1) != 0;
        out.special = biased == 0x1f;
        out.nan = out.special && (bits & 0x3ff) != 0;
        out.low = (bits & 0x3ff) | if biased != 0 { 0x400 } else { 0 };
        out.exponent = (if biased != 0 { biased } else { 1 }) as i64 - 15 - 10;
        return out;
    }
    let biased = (high >> 48) & 0x7fff;
    out.negative = high >> 63 != 0;
    out.special = biased == 0x7fff;
    out.nan = out.special && (high & 0xffffffffffff != 0 || bits != 0);
    out.low = bits;
    out.high = (high & 0xffffffffffff) | if biased != 0 { 0x1000000000000 } else { 0 };
    out.exponent = (if biased != 0 { biased } else { 1 }) as i64 - 16383 - 112;
    out
}
pub(super) fn DecodeExtended(value: LongDouble) -> Result<Decoded, BadAlloc> {
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    let (significand, top) = {
        let mut bytes = [0; 16];
        crate::compat::cpp_try!(super::extended_float_h::StoreExtended80(
            value.bits(),
            &mut bytes
        ));
        (
            u64::from_le_bytes(bytes[..8].try_into().must()),
            u16::from_le_bytes(bytes[8..10].try_into().must()),
        )
    };
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    let (significand, top) = value.words();
    let biased = top & 0x7fff;
    let mut out = Decoded {
        negative: false,
        special: false,
        nan: false,
        low: 0,
        high: 0,
        exponent: 0,
    };
    out.negative = top >> 15 != 0;
    out.special = biased == 0x7fff;
    out.nan = out.special && significand.wrapping_shl(1) != 0;
    out.low = significand;
    out.exponent = (if biased != 0 { biased } else { 1 }) as i64 - 16383 - 63;
    Ok(out)
}
pub(super) fn Magnitude(value: Decoded) -> u128 {
    ((value.high as u128) << 64) | value.low as u128
}
pub(super) fn BitLength(mut value: u128) -> i64 {
    let mut length = 0;
    while value != 0 {
        length += 1;
        value >>= 1;
    }
    length
}
pub(super) fn ShiftSticky(value: u128, count: i64) -> u128 {
    if count <= 0 {
        return value;
    }
    if count >= 128 {
        return u128::from(value != 0);
    }
    let kept = value >> count;
    kept | u128::from((kept << count) != value)
}
pub(super) fn SoftInfinity(negative: bool, kind: SoftFloat, out: &mut StaticValue<'_>) -> bool {
    let narrow = kind != SoftFloat::Quad;
    *out = crate::compat::zeroed::zeroed();
    out.kind = StaticValueKind::Soft;
    out.bits = if narrow {
        (if kind == SoftFloat::BFloat {
            0x7f80
        } else {
            0x7c00
        }) | if negative { 0x8000 } else { 0 }
    } else {
        0
    };
    out.high = if narrow {
        0
    } else {
        0x7fff000000000000 | if negative { 0x8000000000000000 } else { 0 }
    };
    true
}
pub(super) fn FormatOf(kind: SoftFloat) -> &'static InterchangeFormat {
    if kind == SoftFloat::Half {
        &kBinary16
    } else if kind == SoftFloat::BFloat {
        &kBFloat16
    } else {
        &kBinary128
    }
}
pub(super) fn SoftRounded(
    negative: bool,
    magnitude: u128,
    exponent: i64,
    kind: SoftFloat,
    out: &mut StaticValue<'_>,
) -> Result<bool, BadAlloc> {
    *out = crate::compat::zeroed::zeroed();
    out.kind = StaticValueKind::Soft;
    if crate::compat::cpp_try!(RoundInterchangeValue(
        negative,
        magnitude as u64,
        (magnitude >> 64) as u64,
        exponent,
        FormatOf(kind),
        &mut out.bits,
        &mut out.high,
    )) {
        return Ok(true);
    }
    Ok(SoftInfinity(negative, kind, out))
}
pub(super) fn NanPayload(kind: SoftFloat, bits: u64, high: u64) -> u64 {
    if kind == SoftFloat::Half {
        (bits & 0x3ff) << 54
    } else if kind == SoftFloat::BFloat {
        (bits & 0x7f) << 57
    } else {
        ((high & 0xffffffffffff) << 16) | (bits >> 48)
    }
}
pub(super) fn RoundBinary(
    magnitude: u128,
    exponent: i64,
    precision: i64,
    emin: i64,
    significand: &mut u128,
    scale: &mut i64,
) {
    let length = BitLength(magnitude);
    let top = length - 1 + exponent;
    *scale = if top > emin { top } else { emin } - (precision - 1);
    if *scale <= exponent {
        *significand = magnitude << (exponent - *scale);
        return;
    }
    let drop = *scale - exponent;
    if drop > 128 {
        *significand = 0;
        return;
    }
    let kept = if drop == 128 { 0 } else { magnitude >> drop };
    let rest = if drop == 128 {
        magnitude
    } else {
        magnitude & ((1u128 << drop) - 1)
    };
    let half = 1u128 << (drop - 1);
    *significand = kept.wrapping_add(u128::from(rest > half || (rest == half && kept & 1 != 0)));
}
pub(super) fn StandardRounded(
    negative: bool,
    magnitude: u128,
    exponent: i64,
    representation: FundamentalType,
) -> LongDouble {
    let precision = if representation == FundamentalType::Float {
        24
    } else if representation == FundamentalType::Double {
        53
    } else {
        64
    };
    let emax = if representation == FundamentalType::Float {
        127
    } else if representation == FundamentalType::Double {
        1023
    } else {
        16383
    };
    let mut significand = 0;
    let mut scale = 0;
    RoundBinary(
        magnitude,
        exponent,
        precision,
        1 - emax,
        &mut significand,
        &mut scale,
    );
    let rounded = if significand != 0 && BitLength(significand) - 1 + scale > emax {
        LongDouble::from_words(1 << 63, 0x7fff)
    } else {
        // RoundBinary retains at most 64 significand bits plus one rounding
        // carry (2^64). Both source u128 and this signed cast are positive and
        // exactly represented by the existing x87 conversion in that range.
        LongDouble::from_signed128(significand as i128).ldexp(scale as i32)
    };
    if negative { rounded.negated() } else { rounded }
}

#[inline(never)]
pub fn SoftStaticValue<'u>(
    value: &StaticValue<'u>,
    from: Option<&'u Type>,
    target: SoftFloat,
    out: &mut StaticValue<'u>,
) -> Result<bool, BadAlloc> {
    let mut decoded = Decoded {
        negative: false,
        special: false,
        nan: false,
        low: 0,
        high: 0,
        exponent: 0,
    };
    let mut payload = 0;
    if value.kind == StaticValueKind::Soft {
        let source = match from {
            Some(from) => SoftFloatOf(from),
            None => SoftFloat::None,
        };
        if source == SoftFloat::None {
            return Ok(false);
        }
        if source == target {
            *out = *value;
            return Ok(true);
        }
        decoded = DecodeSoft(source, value.bits, value.high);
        payload = NanPayload(source, value.bits, value.high);
    } else if value.kind == StaticValueKind::Floating {
        decoded = crate::compat::cpp_try!(DecodeExtended(value.floating.value));
        payload = decoded.low.wrapping_shl(1);
    } else if value.kind == StaticValueKind::Integer {
        let mut kind = IntegralKind::new(0, false, false, false);
        let is_signed = from.is_some_and(|from| IntegralKindOf(from, &mut kind))
            && kind.is_signed
            && kind.bits > 1;
        decoded.negative = is_signed && value.high >> 63 != 0;
        decoded.low = value.bits;
        decoded.high = value.high;
        if decoded.negative {
            decoded.low = 0u64.wrapping_sub(value.bits);
            decoded.high = (!value.high).wrapping_add(u64::from(value.bits == 0));
        }
    } else {
        return Ok(false);
    }
    *out = crate::compat::zeroed::zeroed();
    out.kind = StaticValueKind::Soft;
    let half = target != SoftFloat::Quad;
    if decoded.special {
        if !decoded.nan {
            payload = 0;
        }
        out.bits = if target == SoftFloat::BFloat {
            0x7f80
                | if decoded.nan {
                    0x40 | (payload >> 57)
                } else {
                    0
                }
                | if decoded.negative { 0x8000 } else { 0 }
        } else if half {
            0x7c00
                | if decoded.nan {
                    0x200 | (payload >> 54)
                } else {
                    0
                }
                | if decoded.negative { 0x8000 } else { 0 }
        } else if decoded.nan {
            payload << 48
        } else {
            0
        };
        out.high = if half {
            0
        } else {
            0x7fff000000000000
                | if decoded.nan {
                    0x800000000000 | (payload >> 16)
                } else {
                    0
                }
                | if decoded.negative {
                    0x8000000000000000
                } else {
                    0
                }
        };
        return Ok(true);
    }
    SoftRounded(
        decoded.negative,
        Magnitude(decoded),
        decoded.exponent,
        target,
        out,
    )
}
#[inline(never)]
pub fn SoftStaticConverted(
    value: &StaticValue<'_>,
    source: SoftFloat,
    mut target: &Type,
    out: &mut StaticValue<'_>,
) -> bool {
    {
        let decoded = DecodeSoft(source, value.bits, value.high);
        let magnitude = Magnitude(decoded);
        target = target.unqualified_type();
        let mut kind = IntegralKind::new(0, false, false, false);
        if IntegralKindOf(target, &mut kind) {
            *out = crate::compat::zeroed::zeroed();
            out.kind = StaticValueKind::Integer;
            if kind.is_bool {
                out.bits = u64::from(decoded.nan || magnitude != 0);
                return true;
            }
            if decoded.special {
                return false;
            }
            let mut whole = magnitude;
            if decoded.exponent >= 0 {
                if BitLength(magnitude) + decoded.exponent > 128 {
                    return false;
                }
                whole <<= decoded.exponent;
            } else {
                whole = if decoded.exponent <= -128 {
                    0
                } else {
                    magnitude >> -decoded.exponent
                };
            }
            if if kind.is_signed {
                whole > (1u128 << (kind.bits - 1)) - if decoded.negative { 0 } else { 1 }
            } else {
                (decoded.negative && whole != 0) || (kind.bits < 128 && whole >> kind.bits != 0)
            } {
                return false;
            }
            let bits = if decoded.negative {
                (!whole).wrapping_add(1)
            } else {
                whole
            };
            out.bits = bits as u64;
            out.high = (bits >> 64) as u64;
            return true;
        }
        if target.kind != TypeKind::Fundamental || !IsFloating(target) {
            return false;
        }
        *out = crate::compat::zeroed::zeroed();
        out.kind = StaticValueKind::Floating;
        let representation =
            FloatingRepresentationForTarget(target.fundamental, target.layout_flags.target());
        if decoded.special {
            let mut special = LongDouble::from_words(1 << 63, 0x7fff);
            if decoded.nan {
                special = LongDouble::from_words(
                    0xc000000000000000 | (NanPayload(source, value.bits, value.high) >> 1),
                    0x7fff,
                );
            }
            out.floating.value = if decoded.negative {
                special.negated()
            } else {
                special
            };
            return true;
        }
        if magnitude == 0 {
            out.floating.value =
                LongDouble::from_words(0, if decoded.negative { 0x8000 } else { 0 });
            return true;
        }
        out.floating.value = StandardRounded(
            decoded.negative,
            magnitude,
            decoded.exponent,
            representation,
        );
        true
    }
}
#[inline(never)]
pub fn IntegralStaticFloating(
    value: &StaticValue<'_>,
    from: Option<&Type>,
    target: &Type,
    out: &mut StaticValue<'_>,
) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    let Some(from) = from else {
        return false;
    };
    if !IntegralKindOf(from, &mut kind) || target.unqualified_type().kind != TypeKind::Fundamental {
        return false;
    }
    let negative = kind.is_signed && kind.bits > 1 && value.high >> 63 != 0;
    let mut magnitude = ((value.high as u128) << 64) | value.bits as u128;
    if negative {
        magnitude = (!magnitude).wrapping_add(1);
    }
    *out = crate::compat::zeroed::zeroed();
    out.kind = StaticValueKind::Floating;
    out.floating.value = if magnitude == 0 {
        LongDouble::from_words(0, 0)
    } else {
        StandardRounded(
            negative,
            magnitude,
            0,
            FloatingRepresentationForTarget(
                target.unqualified_type().fundamental,
                target.layout_flags.target(),
            ),
        )
    };
    true
}

#[inline(never)]
pub fn SoftStaticArithmetic(
    op: TokenKind,
    kind: SoftFloat,
    left: &StaticValue<'_>,
    right: &StaticValue<'_>,
    out: &mut StaticValue<'_>,
) -> Result<bool, BadAlloc> {
    let mut a = DecodeSoft(kind, left.bits, left.high);
    let mut b = DecodeSoft(kind, right.bits, right.high);
    if op == TokenKind::OP_MINUS {
        b.negative = !b.negative;
    }
    let (mut x, mut y) = (Magnitude(a), Magnitude(b));
    if a.nan || b.nan {
        return Ok(false);
    }
    if a.special || b.special || (op == TokenKind::OP_DIV && y == 0) {
        let product_sign = a.negative != b.negative;
        let (infinite, negative);
        if op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS {
            if a.special && b.special && a.negative != b.negative {
                return Ok(false);
            }
            infinite = true;
            negative = if a.special { a.negative } else { b.negative };
        } else if op == TokenKind::OP_STAR {
            if (a.special && y == 0) || (b.special && x == 0) {
                return Ok(false);
            }
            infinite = true;
            negative = product_sign;
        } else if op == TokenKind::OP_DIV {
            if (a.special && b.special) || (!a.special && x == 0 && y == 0 && !b.special) {
                return Ok(false);
            }
            infinite = !b.special;
            negative = product_sign;
        } else {
            return Ok(false);
        }
        return if infinite {
            Ok(SoftInfinity(negative, kind, out))
        } else {
            SoftRounded(negative, 0, 0, kind, out)
        };
    }
    if op == TokenKind::OP_PLUS || op == TokenKind::OP_MINUS {
        if x == 0 && y == 0 {
            return SoftRounded(a.negative && b.negative, 0, 0, kind, out);
        }
        if x == 0 || y == 0 {
            return if x == 0 {
                SoftRounded(b.negative, y, b.exponent, kind, out)
            } else {
                SoftRounded(a.negative, x, a.exponent, kind, out)
            };
        }
        if a.exponent < b.exponent {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut x, &mut y);
        }
        let exponent = a.exponent - 10;
        x <<= 10;
        y = ShiftSticky(y << 10, a.exponent - b.exponent);
        if a.negative == b.negative {
            return SoftRounded(a.negative, x.wrapping_add(y), exponent, kind, out);
        }
        if x == y {
            return SoftRounded(false, 0, 0, kind, out);
        }
        return if x > y {
            SoftRounded(a.negative, x - y, exponent, kind, out)
        } else {
            SoftRounded(b.negative, y - x, exponent, kind, out)
        };
    }
    let negative = a.negative != b.negative;
    if op == TokenKind::OP_STAR {
        if x == 0 || y == 0 {
            return SoftRounded(negative, 0, 0, kind, out);
        }
        let (x0, x1, y0, y1) = (x as u64, (x >> 64) as u64, y as u64, (y >> 64) as u64);
        let (p00, p01, p10, p11) = (
            x0 as u128 * y0 as u128,
            x0 as u128 * y1 as u128,
            x1 as u128 * y0 as u128,
            x1 as u128 * y1 as u128,
        );
        let middle = (p00 >> 64)
            .wrapping_add(p01 as u64 as u128)
            .wrapping_add(p10 as u64 as u128);
        let low = (middle << 64) | p00 as u64 as u128;
        let high = p11
            .wrapping_add(p01 >> 64)
            .wrapping_add(p10 >> 64)
            .wrapping_add(middle >> 64);
        if high == 0 {
            return SoftRounded(negative, low, a.exponent + b.exponent, kind, out);
        }
        let shift = BitLength(high) + 2;
        let product = (high << (128 - shift))
            | (low >> shift)
            | u128::from(low & ((1u128 << shift) - 1) != 0);
        return SoftRounded(
            negative,
            product,
            a.exponent + b.exponent + shift,
            kind,
            out,
        );
    }
    if op != TokenKind::OP_DIV {
        return Ok(false);
    }
    if x == 0 {
        return SoftRounded(negative, 0, 0, kind, out);
    }
    let mut exponent = a.exponent - b.exponent;
    while x < y {
        x <<= 1;
        exponent -= 1;
    }
    while x >= y << 1 {
        y <<= 1;
        exponent += 1;
    }
    let mut quotient = 0u128;
    for _ in 0..125 {
        quotient <<= 1;
        if x >= y {
            x -= y;
            quotient |= 1;
        }
        x <<= 1;
    }
    SoftRounded(
        negative,
        quotient | u128::from(x != 0),
        exponent - 124,
        kind,
        out,
    )
}
pub fn SoftFloatOfValue(r#type: IrType) -> SoftFloat {
    if !r#type.is_object() {
        return SoftFloat::None;
    }
    if r#type.bytes() == 2 {
        SoftFloat::Half
    } else {
        SoftFloat::Quad
    }
}

struct SoftFloatSpec {
    name: &'static [u8],
    parameters: &'static [u8],
    result: u8,
}
const kSoftFloat: [SoftFloatSpec; 49] = [
    SoftFloatSpec {
        name: b"__addtf3",
        parameters: b"qq",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__subtf3",
        parameters: b"qq",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__multf3",
        parameters: b"qq",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__divtf3",
        parameters: b"qq",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__negtf2",
        parameters: b"q",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__eqtf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__netf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__lttf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__letf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__gttf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__getf2",
        parameters: b"qq",
        result: b'c',
    },
    SoftFloatSpec {
        name: b"__extendsftf2",
        parameters: b"f",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__extenddftf2",
        parameters: b"d",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__extendxftf2",
        parameters: b"x",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__trunctfsf2",
        parameters: b"q",
        result: b'f',
    },
    SoftFloatSpec {
        name: b"__trunctfdf2",
        parameters: b"q",
        result: b'd',
    },
    SoftFloatSpec {
        name: b"__trunctfxf2",
        parameters: b"q",
        result: b'x',
    },
    SoftFloatSpec {
        name: b"__floatsitf",
        parameters: b"i",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__floatunsitf",
        parameters: b"u",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__floatditf",
        parameters: b"l",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__floatunditf",
        parameters: b"l",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__floattitf",
        parameters: b"t",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__floatuntitf",
        parameters: b"t",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__fixtfsi",
        parameters: b"q",
        result: b'i',
    },
    SoftFloatSpec {
        name: b"__fixunstfsi",
        parameters: b"q",
        result: b'u',
    },
    SoftFloatSpec {
        name: b"__fixtfdi",
        parameters: b"q",
        result: b'l',
    },
    SoftFloatSpec {
        name: b"__fixunstfdi",
        parameters: b"q",
        result: b'l',
    },
    SoftFloatSpec {
        name: b"__fixtfti",
        parameters: b"q",
        result: b't',
    },
    SoftFloatSpec {
        name: b"__fixunstfti",
        parameters: b"q",
        result: b't',
    },
    SoftFloatSpec {
        name: b"sqrt",
        parameters: b"d",
        result: b'd',
    },
    SoftFloatSpec {
        name: b"sqrtf",
        parameters: b"f",
        result: b'f',
    },
    SoftFloatSpec {
        name: b"rint",
        parameters: b"d",
        result: b'd',
    },
    SoftFloatSpec {
        name: b"rintf",
        parameters: b"f",
        result: b'f',
    },
    SoftFloatSpec {
        name: b"__extendhfsf2",
        parameters: b"h",
        result: b'f',
    },
    SoftFloatSpec {
        name: b"__extendhfdf2",
        parameters: b"h",
        result: b'd',
    },
    SoftFloatSpec {
        name: b"__extendhfxf2",
        parameters: b"h",
        result: b'x',
    },
    SoftFloatSpec {
        name: b"__extendhftf2",
        parameters: b"h",
        result: b'q',
    },
    SoftFloatSpec {
        name: b"__truncsfhf2",
        parameters: b"f",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__truncdfhf2",
        parameters: b"d",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__truncxfhf2",
        parameters: b"x",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__trunctfhf2",
        parameters: b"q",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__floattihf",
        parameters: b"t",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__floatuntihf",
        parameters: b"t",
        result: b'h',
    },
    SoftFloatSpec {
        name: b"__fixhfti",
        parameters: b"h",
        result: b't',
    },
    SoftFloatSpec {
        name: b"__fixunshfti",
        parameters: b"h",
        result: b't',
    },
    SoftFloatSpec {
        name: b"__truncsfbf2",
        parameters: b"f",
        result: b'b',
    },
    SoftFloatSpec {
        name: b"__truncdfbf2",
        parameters: b"d",
        result: b'b',
    },
    SoftFloatSpec {
        name: b"__truncxfbf2",
        parameters: b"x",
        result: b'b',
    },
    SoftFloatSpec {
        name: b"__trunctfbf2",
        parameters: b"q",
        result: b'b',
    },
];
const _: [(); SoftFloatHelper::Count as usize] = [(); kSoftFloat.len()];
/// The shape of a helper's parameter or result: a `_Float16` has one on
/// AArch64 alone, where it takes a vector register.
fn SpecShape(code: u8, target: Target) -> AggregateShape {
    match code {
        b'q' if needs_aggregate_shape(target) => shape(AggregateElement::F128, 1),
        b'h' | b'b' if is_aarch64(target) => shape(AggregateElement::F16, 1),
        _ => AggregateShape::default(),
    }
}

pub(super) fn SpecType(code: u8, target: Target) -> IrType {
    match code {
        b'h' | b'b' => IrType::object(2, 1),
        b'q' => IrType::object(
            16,
            if data_layout(target).long_double_alignment == 8 {
                3
            } else {
                4
            },
        ),
        b'f' => IrType::scalar(IrKind::F32),
        b'd' => IrType::scalar(IrKind::F64),
        b'x' => IrType::scalar(IrKind::F80),
        b'i' => IrType::scalar(IrKind::I32),
        b'u' => IrType::scalar(IrKind::U32),
        b't' => IrType::scalar(IrKind::I128),
        b'c' => IrType::scalar(
            if is_aarch64(target) || data_layout(target).pointer_bytes == 4 {
                IrKind::I32
            } else {
                IrKind::I64
            },
        ),
        _ => IrType::scalar(IrKind::I64),
    }
}
pub(super) fn SpecKind(code: u8) -> SoftFloat {
    if code == b'h' {
        SoftFloat::Half
    } else if code == b'b' {
        SoftFloat::BFloat
    } else if code == b'q' {
        SoftFloat::Quad
    } else {
        SoftFloat::None
    }
}
pub(super) fn FloatingHelper(kind: IrKind, soft: SoftFloat, widen: bool) -> SoftFloatHelper {
    let index = if kind == IrKind::F32 {
        0
    } else if kind == IrKind::F64 {
        1
    } else {
        2
    };
    const kToQuad: [SoftFloatHelper; 3] = [
        SoftFloatHelper::ExtendSFTF,
        SoftFloatHelper::ExtendDFTF,
        SoftFloatHelper::ExtendXFTF,
    ];
    const kFromQuad: [SoftFloatHelper; 3] = [
        SoftFloatHelper::TruncTFSF,
        SoftFloatHelper::TruncTFDF,
        SoftFloatHelper::TruncTFXF,
    ];
    const kToHalf: [SoftFloatHelper; 3] = [
        SoftFloatHelper::TruncSFHF,
        SoftFloatHelper::TruncDFHF,
        SoftFloatHelper::TruncXFHF,
    ];
    const kFromHalf: [SoftFloatHelper; 3] = [
        SoftFloatHelper::ExtendHFSF,
        SoftFloatHelper::ExtendHFDF,
        SoftFloatHelper::ExtendHFXF,
    ];
    if soft == SoftFloat::Quad {
        if widen {
            kToQuad[index]
        } else {
            kFromQuad[index]
        }
    } else if widen {
        kToHalf[index]
    } else {
        kFromHalf[index]
    }
}
pub(super) fn SignedIntegral(r#type: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(r#type, &mut kind) && kind.is_signed && kind.bits > 1
}

use super::lowir_instruction_h::SymbolId;
use super::lowir_program_h::{Parameter, Signature, SymbolKind};
use super::symbol_lowering_cpp::SymbolFailure;
use crate::compat::{byte_string::ByteString, vector};
impl ProgramLowering<'_> {
    pub fn soft_float_helper(&self, which: SoftFloatHelper) -> Result<SymbolId, SymbolFailure> {
        let index = which as usize;
        if self.soft_float_helpers_.is_empty() {
            crate::compat::cpp_try!(self.soft_float_helpers_.assign(
                SoftFloatHelper::Count as usize,
                super::lowir_instruction_h::kNoId,
            ));
        }
        if self.soft_float_helpers_.at(index) != super::lowir_instruction_h::kNoId {
            return Ok(self.soft_float_helpers_.at(index));
        }
        let spec = &kSoftFloat[index];
        let spelling = crate::compat::cpp_try!(ByteString::concat(
            b"__cppgm_libgcc_",
            if spec.name[0] == b'_' {
                &spec.name[2..]
            } else {
                spec.name
            },
        ));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        let mut signature = Signature {
            first_parameter: self.program_.parameters_len() as u32,
            parameter_count: 0,
            result: IrType::scalar(IrKind::Void),
            boundary: Default::default(),
        };
        let count = spec.parameters.len() as u32;
        for i in 0..count {
            let mut parameter = Parameter {
                name: crate::compat::cpp_try!(self.argument_name(i)),
                r#type: SpecType(spec.parameters[i as usize], self.program_.target()),
                metadata: Default::default(),
            };
            parameter.metadata.classes =
                if self.darwin_host_objects() && spec.parameters[i as usize] == b'h' {
                    OC_STATED.0 | EB_INTEGER.0
                } else {
                    self.soft_float_classes(SpecKind(spec.parameters[i as usize]))
                };
            parameter.metadata.shape =
                SpecShape(spec.parameters[i as usize], self.program_.target());
            crate::compat::cpp_try!(self.program_.push_parameter(parameter));
        }
        signature.parameter_count = count;
        signature.result = SpecType(spec.result, self.program_.target());
        signature.boundary.result_classes = if self.darwin_host_objects() && spec.result == b'h' {
            OC_STATED.0 | EB_INTEGER.0
        } else {
            self.soft_float_classes(SpecKind(spec.result))
        };
        signature.boundary.result_shape = SpecShape(spec.result, self.program_.target());
        signature.boundary.unwind = CUM_NO;
        let id = crate::compat::cpp_try!(self.program_.add_signature(&signature));
        crate::compat::cpp_try!(self.program_.declare_function(
            symbol,
            SymbolKind::FunctionDeclaration,
            id,
        ));
        self.program_.set_symbol_linkage(symbol as usize, LLM_C);
        self.program_
            .set_symbol_binding(symbol as usize, SBM_STRONG);
        let object = crate::compat::cpp_try!(self.intern_bytes(spec.name));
        self.program_.set_symbol_object(symbol as usize, object);
        self.soft_float_helpers_.set_at(index, symbol);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .declarations
                .set(self.counters_.declarations.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.declarations.get();
                counter.pre_increment();
                self.counters_.declarations.set(counter);
            }
        }
        Ok(symbol)
    }
}

use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::ConversionContext;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{BinaryOp, ComparePredicate, ConvertOp, UnaryOp, integer_bits};
use super::program_lowering_h::LoweringError;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn soft_call(
        &self,
        which: SoftFloatHelper,
        first: &RValue,
        second: Option<&RValue>,
    ) -> Result<RValue, EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(first.value));
        if let Some(second) = second {
            crate::compat::cpp_try!(self.arguments_.push(second.value));
        }
        let ty = SpecType(kSoftFloat[which as usize].result, self.program_.target());
        let symbol = crate::compat::cpp_try!(self.lowering_.soft_float_helper(which));
        let value = crate::compat::cpp_try!(self.emit_call(
            ty,
            Value::symbol(symbol),
            base,
            kNoId,
            false,
            false,
        ));
        Ok(RValue { r#type: ty, value })
    }

    #[inline(never)]
    pub fn soft_constant(
        &self,
        kind: SoftFloat,
        low: u64,
        high: u64,
    ) -> Result<RValue, EmissionFailure> {
        let target = self.program_.target();
        let ty = SpecType(if kind == SoftFloat::Half { b'h' } else { b'q' }, target);
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::SoftFloat, ty)
        ));
        let address = crate::compat::cpp_try!(self.address_of(&storage));
        let mut word: Place = crate::compat::zeroed::zeroed();
        word.storage = address;
        if kind != SoftFloat::Quad {
            let u16 = IrType::scalar(IrKind::U16);
            let value = crate::compat::cpp_try!(self.integer(u16, low));
            crate::compat::cpp_try!(self.store(u16, &value, &word));
        } else {
            let i64 = IrType::scalar(IrKind::I64);
            let value = crate::compat::cpp_try!(self.integer(i64, low));
            crate::compat::cpp_try!(self.store(i64, &value, &word));
            let eight = crate::compat::cpp_try!(self.integer(i64, 8));
            word.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_FIELD.0,
                address,
                &eight,
            ))
            .value;
            let value = crate::compat::cpp_try!(self.integer(i64, high));
            crate::compat::cpp_try!(self.store(i64, &value, &word));
        }
        self.load(ty, &storage)
    }

    pub fn soft_zero(&self, kind: SoftFloat) -> Result<RValue, EmissionFailure> {
        self.soft_constant(kind, 0, 0)
    }

    #[inline(never)]
    pub fn soft_convert(
        &self,
        value: &RValue,
        from: &'u Type,
        to: &'u Type,
    ) -> Result<RValue, EmissionFailure> {
        let source = SoftFloatOf(from);
        let target = SoftFloatOf(to);
        let f32 = IrType::scalar(IrKind::F32);
        let i32 = IrType::scalar(IrKind::I32);
        if source == SoftFloat::BFloat || target == SoftFloat::BFloat {
            return self.bfloat_convert(value, from, to);
        }
        if source != SoftFloat::None && target != SoftFloat::None {
            if source == target {
                return Ok(*value);
            }
            return self.soft_call(
                if target == SoftFloat::Quad {
                    SoftFloatHelper::ExtendHFTF
                } else {
                    SoftFloatHelper::TruncTFHF
                },
                value,
                None,
            );
        }
        if target != SoftFloat::None {
            if IsFloating(from) {
                return self.soft_call(
                    FloatingHelper(value.r#type.kind(), target, true),
                    value,
                    None,
                );
            }
            let is_signed = SignedIntegral(from);
            let bits = integer_bits(value.r#type.kind());
            if bits == 128 {
                return self.soft_call(
                    if target == SoftFloat::Quad {
                        if is_signed {
                            SoftFloatHelper::FloatTITF
                        } else {
                            SoftFloatHelper::FloatUnsTITF
                        }
                    } else if is_signed {
                        SoftFloatHelper::FloatTIHF
                    } else {
                        SoftFloatHelper::FloatUnsTIHF
                    },
                    value,
                    None,
                );
            }
            if target == SoftFloat::Half {
                let wide = crate::compat::cpp_try!(self.convert_op(
                    if is_signed {
                        ConvertOp::SIToFP
                    } else {
                        ConvertOp::UIToFP
                    },
                    f32,
                    value,
                ));
                return self.soft_call(SoftFloatHelper::TruncSFHF, &wide, None);
            }
            if bits == 64 {
                return self.soft_call(
                    if is_signed {
                        SoftFloatHelper::FloatDITF
                    } else {
                        SoftFloatHelper::FloatUnsDITF
                    },
                    value,
                    None,
                );
            }
            if bits == 32 && !is_signed {
                return self.soft_call(SoftFloatHelper::FloatUnsSITF, value, None);
            }
            let wide = crate::compat::cpp_try!(self.convert_integer(
                value,
                Some(from),
                i32,
                ConversionContext::Operand,
                true,
                false,
            ));
            return self.soft_call(SoftFloatHelper::FloatSITF, &wide, None);
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        if storage.is_float() {
            if source == SoftFloat::Half {
                let wide = crate::compat::cpp_try!(self.soft_call(
                    SoftFloatHelper::ExtendHFSF,
                    value,
                    None,
                ));
                return if storage == f32 {
                    Ok(wide)
                } else {
                    self.convert_op(ConvertOp::FPExt, storage, &wide)
                };
            }
            return self.soft_call(FloatingHelper(storage.kind(), source, false), value, None);
        }
        let is_signed = SignedIntegral(to);
        let bits = integer_bits(storage.kind());
        if bits == 128 {
            return self.soft_call(
                if source == SoftFloat::Quad {
                    if is_signed {
                        SoftFloatHelper::FixTFTI
                    } else {
                        SoftFloatHelper::FixUnsTFTI
                    }
                } else if is_signed {
                    SoftFloatHelper::FixHFTI
                } else {
                    SoftFloatHelper::FixUnsHFTI
                },
                value,
                None,
            );
        }
        if source == SoftFloat::Half {
            let wide =
                crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, value, None,));
            return self.convert_op(
                if is_signed {
                    ConvertOp::FPToSI
                } else {
                    ConvertOp::FPToUI
                },
                storage,
                &wide,
            );
        }
        if bits == 64 {
            return self.soft_call(
                if is_signed {
                    SoftFloatHelper::FixTFDI
                } else {
                    SoftFloatHelper::FixUnsTFDI
                },
                value,
                None,
            );
        }
        if bits == 32 && !is_signed {
            return self.soft_call(SoftFloatHelper::FixUnsTFSI, value, None);
        }
        let whole = crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::FixTFSI, value, None));
        if bits == 32 {
            return Ok(whole);
        }
        self.convert_op(ConvertOp::Trunc, storage, &whole)
    }

    pub fn bfloat_convert(
        &self,
        value: &RValue,
        from: &'u Type,
        to: &'u Type,
    ) -> Result<RValue, EmissionFailure> {
        let f32 = IrType::scalar(IrKind::F32);
        let source = SoftFloatOf(from);
        let target = SoftFloatOf(to);
        if source == target {
            return Ok(*value);
        }
        if target == SoftFloat::BFloat {
            if source == SoftFloat::Quad {
                return self.soft_call(SoftFloatHelper::TruncTFBF, value, None);
            }
            if source == SoftFloat::Half {
                let wide = crate::compat::cpp_try!(self.soft_call(
                    SoftFloatHelper::ExtendHFSF,
                    value,
                    None,
                ));
                return self.soft_call(SoftFloatHelper::TruncSFBF, &wide, None);
            }
            if IsFloating(from) {
                let kind = value.r#type.kind();
                return self.soft_call(
                    if kind == IrKind::F32 {
                        SoftFloatHelper::TruncSFBF
                    } else if kind == IrKind::F64 {
                        SoftFloatHelper::TruncDFBF
                    } else {
                        SoftFloatHelper::TruncXFBF
                    },
                    value,
                    None,
                );
            }
            let is_signed = SignedIntegral(from);
            let wide = crate::compat::cpp_try!(self.convert_op(
                if is_signed {
                    ConvertOp::SIToFP
                } else {
                    ConvertOp::UIToFP
                },
                f32,
                value,
            ));
            return self.soft_call(SoftFloatHelper::TruncSFBF, &wide, None);
        }
        let wide = crate::compat::cpp_try!(self.bfloat_widened(value));
        if target == SoftFloat::Half {
            return self.soft_call(SoftFloatHelper::TruncSFHF, &wide, None);
        }
        if target == SoftFloat::Quad {
            return self.soft_call(SoftFloatHelper::ExtendSFTF, &wide, None);
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        if storage.is_float() {
            return if storage.kind() == IrKind::F32 {
                Ok(wide)
            } else {
                self.convert_op(ConvertOp::FPExt, storage, &wide)
            };
        }
        self.convert_op(
            if SignedIntegral(to) {
                ConvertOp::FPToSI
            } else {
                ConvertOp::FPToUI
            },
            storage,
            &wide,
        )
    }

    #[inline(never)]
    pub fn bfloat_widened(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        let u16 = IrType::scalar(IrKind::U16);
        let i32 = IrType::scalar(IrKind::I32);
        let mut half: Place = crate::compat::zeroed::zeroed();
        half.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::SoftFloat, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &half));
        let mut bits: Place = crate::compat::zeroed::zeroed();
        bits.storage = crate::compat::cpp_try!(self.address_of(&half));
        // GNU evaluates the right nested integer argument before the left load.
        let shift = crate::compat::cpp_try!(self.integer(i32, 16));
        let loaded = crate::compat::cpp_try!(self.load(u16, &bits));
        let extended = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i32, &loaded));
        let upper = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, i32, &extended, &shift, 0));
        let mut word: Place = crate::compat::zeroed::zeroed();
        word.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::SoftFloat, i32)
        ));
        crate::compat::cpp_try!(self.store(i32, &upper, &word));
        self.load(IrType::scalar(IrKind::F32), &word)
    }

    #[inline(never)]
    pub fn soft_arithmetic(
        &self,
        op: BinaryOp,
        kind: SoftFloat,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        if kind == SoftFloat::BFloat {
            let b = crate::compat::cpp_try!(self.bfloat_widened(right));
            let a = crate::compat::cpp_try!(self.bfloat_widened(left));
            let result =
                crate::compat::cpp_try!(self.binary(op, IrType::scalar(IrKind::F32), &a, &b, 0,));
            return self.soft_call(SoftFloatHelper::TruncSFBF, &result, None);
        }
        if kind == SoftFloat::Quad {
            const HELPERS: [SoftFloatHelper; 4] = [
                SoftFloatHelper::AddTF,
                SoftFloatHelper::SubTF,
                SoftFloatHelper::MulTF,
                SoftFloatHelper::DivTF,
            ];
            return self.soft_call(HELPERS[op.0 as usize], left, Some(right));
        }
        let f32 = IrType::scalar(IrKind::F32);
        let a = crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, left, None));
        let b = crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, right, None));
        let result = crate::compat::cpp_try!(self.binary(op, f32, &a, &b, 0));
        self.soft_call(SoftFloatHelper::TruncSFHF, &result, None)
    }

    #[inline(never)]
    pub fn soft_negate(&self, kind: SoftFloat, value: &RValue) -> Result<RValue, EmissionFailure> {
        if kind == SoftFloat::Quad {
            let ty = SpecType(b'q', self.program_.target());
            let i64 = IrType::scalar(IrKind::I64);
            let mut storage: Place = crate::compat::zeroed::zeroed();
            storage.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::SoftFloat, ty)
            ));
            crate::compat::cpp_try!(self.store(ty, value, &storage));
            let mut high: Place = crate::compat::zeroed::zeroed();
            let eight = crate::compat::cpp_try!(self.integer(i64, 8));
            let address = crate::compat::cpp_try!(self.address_of(&storage));
            high.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_FIELD.0,
                address,
                &eight,
            ))
            .value;
            let sign = crate::compat::cpp_try!(self.integer(i64, 1 << 63));
            let word = crate::compat::cpp_try!(self.load(i64, &high));
            let changed = crate::compat::cpp_try!(self.binary(BinaryOp::Xor, i64, &word, &sign, 0));
            crate::compat::cpp_try!(self.store(i64, &changed, &high));
            return self.load(ty, &storage);
        }
        if kind == SoftFloat::BFloat {
            let wide = crate::compat::cpp_try!(self.bfloat_widened(value));
            let negative = crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &wide));
            return self.soft_call(SoftFloatHelper::TruncSFBF, &negative, None);
        }
        let wide =
            crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, value, None));
        let negative = crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &wide));
        self.soft_call(SoftFloatHelper::TruncSFHF, &negative, None)
    }

    pub fn half_magnitude_at_least(
        &self,
        x: &RValue,
        bits: u64,
    ) -> Result<RValue, EmissionFailure> {
        let positive = crate::compat::cpp_try!(self.soft_constant(SoftFloat::Half, bits, 0));
        let negative =
            crate::compat::cpp_try!(self.soft_constant(SoftFloat::Half, bits | 0x8000, 0));
        let below = crate::compat::cpp_try!(self.soft_compare(
            ComparePredicate::Le,
            SoftFloat::Half,
            x,
            &negative,
        ));
        let below = crate::compat::cpp_try!(self.truth_i32(&below));
        let above = crate::compat::cpp_try!(self.soft_compare(
            ComparePredicate::Ge,
            SoftFloat::Half,
            x,
            &positive,
        ));
        let above = crate::compat::cpp_try!(self.truth_i32(&above));
        self.binary(BinaryOp::Or, IrType::scalar(IrKind::I32), &above, &below, 0)
    }

    pub fn soft_compare(
        &self,
        predicate: ComparePredicate,
        kind: SoftFloat,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        self.soft_compare_signaling(predicate, kind, left, right, false)
    }

    #[inline(never)]
    pub(super) fn soft_compare_signaling(
        &self,
        predicate: ComparePredicate,
        kind: SoftFloat,
        left: &RValue,
        right: &RValue,
        signaling: bool,
    ) -> Result<RValue, EmissionFailure> {
        if kind == SoftFloat::Half {
            let f32 = IrType::scalar(IrKind::F32);
            let wide_right =
                crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, right, None));
            let wide_left =
                crate::compat::cpp_try!(self.soft_call(SoftFloatHelper::ExtendHFSF, left, None));
            return self.compare_signaling(predicate, f32, &wide_left, &wide_right, signaling);
        }
        if kind == SoftFloat::BFloat {
            let wide_right = crate::compat::cpp_try!(self.bfloat_widened(right));
            let wide_left = crate::compat::cpp_try!(self.bfloat_widened(left));
            return self.compare_signaling(
                predicate,
                IrType::scalar(IrKind::F32),
                &wide_left,
                &wide_right,
                signaling,
            );
        }
        if self.fenv_access() && signaling {
            return self.quad_compare(predicate, left, right, true);
        }
        const HELPERS: [SoftFloatHelper; 6] = [
            SoftFloatHelper::EqTF,
            SoftFloatHelper::NeTF,
            SoftFloatHelper::LtTF,
            SoftFloatHelper::LeTF,
            SoftFloatHelper::GtTF,
            SoftFloatHelper::GeTF,
        ];
        let index = predicate.0 as usize;
        if index >= HELPERS.len() {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"an unsigned comparison of binary128 values",
            ))
            .into());
        }
        let result = crate::compat::cpp_try!(self.soft_call(HELPERS[index], left, Some(right)));
        let zero = crate::compat::cpp_try!(self.integer(result.r#type, 0));
        self.compare(predicate, result.r#type, &result, &zero)
    }
}

use super::ast_expressions_h::{BinaryExpr, Expr, ExprKind, UnaryExpr};
use super::expression_facts_h::kOperatorCall;

fn ArithmeticCode(op: TokenKind) -> BinaryOp {
    if op == TokenKind::OP_PLUS {
        BinaryOp::Add
    } else if op == TokenKind::OP_MINUS {
        BinaryOp::Sub
    } else if op == TokenKind::OP_STAR {
        BinaryOp::Mul
    } else {
        BinaryOp::Div
    }
}

fn ArithmeticToken(op: TokenKind) -> bool {
    op == TokenKind::OP_PLUS
        || op == TokenKind::OP_MINUS
        || op == TokenKind::OP_STAR
        || op == TokenKind::OP_DIV
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn bfloat_operation(&self, expr: Node<'u, Expr>) -> bool {
        let e = Unparenthesized(expr);
        let Some(facts) = e.facts.get() else {
            return false;
        };
        let Some(ty) = facts.r#type.get() else {
            return false;
        };
        if facts.flags() & kOperatorCall != 0 || SoftFloatOf(ty) != SoftFloat::BFloat {
            return false;
        }
        match e.kind {
            ExprKind::Binary => {
                let binary = e.downcast::<BinaryExpr>().must();
                ArithmeticToken(binary.op)
            }
            ExprKind::Unary => {
                let unary = e.downcast::<UnaryExpr>().must();
                unary.op == TokenKind::OP_PLUS || unary.op == TokenKind::OP_MINUS
            }
            _ => false,
        }
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn bfloat_compound(
        &self,
        expr: Node<'u, BinaryExpr>,
        op: TokenKind,
        left_type: &'u Type,
        old: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let operation = expr.get().base_.facts.get().must().target().must();
        let f32 = IrType::scalar(IrKind::F32);
        let converted = crate::compat::cpp_try!(self.convert(
            old,
            left_type,
            operation,
            ConversionContext::CompoundAssignment,
            false,
        ));
        let left = crate::compat::cpp_try!(self.bfloat_widened(&converted));
        let single = self
            .lowering_
            .unit_graph()
            .types
            .fundamental_ref(FundamentalType::Float)
            .must();
        let value = crate::compat::cpp_try!(self.binary(ArithmeticCode(op), f32, &left, right, 0));
        let value = crate::compat::cpp_try!(self.convert(
            &value,
            single,
            left_type,
            ConversionContext::CompoundAssignment,
            false,
        ));
        self.fit(&value, left_type)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn bfloat_arithmetic(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let value = crate::compat::cpp_try!(self.bfloat_promoted(expr));
        self.soft_call(SoftFloatHelper::TruncSFBF, &value, None)
    }

    #[inline(never)]
    pub fn bfloat_promoted(&self, expr: Node<'u, Expr>) -> Result<RValue, EmissionFailure> {
        let f32 = IrType::scalar(IrKind::F32);
        if !self.bfloat_operation(expr) {
            let value = crate::compat::cpp_try!(self.rvalue(expr));
            let value = crate::compat::cpp_try!(self.apply_conversion(
                expr,
                &value,
                ConversionContext::Operand,
            ));
            return self.bfloat_widened(&value);
        }
        let mut e = Unparenthesized(expr);
        if e.kind == ExprKind::Unary {
            let negation = e.downcast::<UnaryExpr>().must();
            let value =
                crate::compat::cpp_try!(self.bfloat_promoted(negation.get().operand.get().must()));
            return if negation.op == TokenKind::OP_MINUS {
                self.unary(UnaryOp::Neg, &value)
            } else {
                Ok(value)
            };
        }
        let mut chain: Vec<Node<'u, BinaryExpr>> = Vec::new();
        while e.kind == ExprKind::Binary && self.bfloat_operation(e) {
            let binary = e.downcast::<BinaryExpr>().must();
            crate::compat::cpp_try!(vector::push(&mut chain, binary));
            e = Unparenthesized(chain.last().must().get().left.get().must());
        }
        let mut value = crate::compat::cpp_try!(
            self.bfloat_promoted(chain.last().must().get().left.get().must())
        );
        for i in (0..chain.len()).rev() {
            let right =
                crate::compat::cpp_try!(self.bfloat_promoted(chain[i].get().right.get().must()));
            value = crate::compat::cpp_try!(self.binary(
                ArithmeticCode(chain[i].op),
                f32,
                &value,
                &right,
                0,
            ));
        }
        Ok(value)
    }
}
