use super::binary128_h as binary128;
use super::constant_values_h::{
    Binary128Type, Binary128Value, ConstValueDraft, FloatingValue, IntegerValue, ValueKind,
    WideBits, WideValue,
};
use super::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use super::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf};
use super::semantic_types_h::{Type, TypeKind};
use super::token_kind_h::TokenKind;
use crate::compat::{BadAlloc, long_double::LongDouble};
use std::cmp::Ordering;

#[inline(always)]
fn binary128_bits(value: &ConstValueDraft<'_>) -> binary128::Bits {
    binary128::Bits {
        low: value.bits(),
        high: value.high_bits(),
    }
}

pub fn Binary128FromHost<'a>(
    r#type: Option<&'a Type>,
    value: LongDouble,
) -> Result<ConstValueDraft<'a>, BadAlloc> {
    let mut bits = binary128::Bits::default();
    if !crate::compat::cpp_try!(binary128::from_host(value, &mut bits)) {
        return Ok(ConstValueDraft::zero());
    }
    Ok(Binary128Value(r#type, bits.low, bits.high))
}

pub(super) fn binary128_zero(value: &ConstValueDraft<'_>) -> bool {
    binary128::zero(binary128_bits(value))
}

pub(super) fn floating_signaling(value: &ConstValueDraft<'_>) -> Result<bool, BadAlloc> {
    if value.kind == ValueKind::Binary128 {
        return Ok(binary128::nan(binary128_bits(value)) && ((value.high_bits() >> 47) & 1) == 0);
    }
    if value.kind != ValueKind::Floating {
        return Ok(false);
    }
    let floating = value.floating().value;
    if floating.compare(floating).is_some() {
        return Ok(false);
    }
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    let significand = {
        let mut bytes = [0; 16];
        crate::compat::cpp_try!(super::extended_float_h::StoreExtended80(
            floating.bits(),
            &mut bytes,
        ));
        u64::from_le_bytes(bytes[..8].try_into().unwrap())
    };
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    let significand = floating.words().0;
    Ok(((significand >> 62) & 1) == 0)
}

pub(super) fn static_floating_zero_division<'a>(
    left: &ConstValueDraft<'a>,
    right: &ConstValueDraft<'a>,
    left_type: impl FnOnce() -> &'a Type,
) -> Result<Option<ConstValueDraft<'a>>, BadAlloc> {
    if left.kind == ValueKind::Binary128 {
        let a = binary128_bits(left);
        let b = binary128_bits(right);
        if !binary128::zero(b) {
            return Ok(None);
        }
        let mut value = binary128::infinity();
        if binary128::nan(a) {
            value = binary128::Bits {
                low: a.low,
                high: a.high | binary128::quiet_nan(0).high,
            };
        } else if binary128::zero(a) {
            value = binary128::quiet_nan(0);
        } else if binary128::negative(a) != binary128::negative(b) {
            value = binary128::negate(value);
        }
        return Ok(Some(Binary128Value(left.r#type(), value.low, value.high)));
    }
    let right = right.floating().value;
    if right.compare(LongDouble::ZERO) != Some(Ordering::Equal) {
        return Ok(None);
    }
    let infinity = LongDouble::infinity(false);
    let floating = left.floating().value;
    let value = if floating.compare(floating).is_none() {
        floating
    } else if floating.compare(LongDouble::ZERO) == Some(Ordering::Equal) {
        LongDouble::from_words(0xc000000000000000, 0x7fff)
    } else if floating.is_sign_negative() != right.is_sign_negative() {
        infinity.negated()
    } else {
        infinity
    };
    Ok(Some(crate::compat::cpp_try!(FloatingValue(
        left_type(),
        value
    ))))
}

pub(super) fn constant_sine<'a>(
    value: &ConstValueDraft<'a>,
    source_type: impl FnOnce() -> &'a Type,
) -> Result<ConstValueDraft<'a>, BadAlloc> {
    let ty = value.r#type();
    if value.kind == ValueKind::Binary128 {
        if binary128_zero(value) {
            return Ok(*value);
        }
        let mut input = LongDouble::ZERO;
        let bits = binary128_bits(value);
        if binary128::finite(bits) && binary128::to_host(bits, 113, 16383, &mut input) {
            return Binary128FromHost(ty, input.sin());
        }
        return Ok(ConstValueDraft::zero());
    }
    if value.kind != ValueKind::Floating {
        return Ok(ConstValueDraft::zero());
    }
    let floating = value.floating().value;
    if floating.compare(floating).is_none() || floating.is_infinite() {
        return Ok(ConstValueDraft::zero());
    }

    let ty = source_type();
    match FloatingRepresentationForTarget(ty.fundamental, ty.layout_flags.target()) {
        FundamentalType::Float => {
            FloatingValue(ty, LongDouble::from_float(floating.to_float().sin()))
        }
        FundamentalType::Double => {
            FloatingValue(ty, LongDouble::from_double(floating.to_double().sin()))
        }
        FundamentalType::LongDouble => {
            #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
            let value = LongDouble::from_bits(crate::compat::cpp_try!(
                super::extended_float_h::RoundExtended80(floating.sin().bits())
            ));
            #[cfg(not(any(
                target_os = "wasi",
                all(target_arch = "aarch64", target_os = "linux")
            )))]
            let value = floating.sin();
            FloatingValue(ty, value)
        }
        _ => Ok(ConstValueDraft::zero()),
    }
}

pub(super) fn convert_binary128<'a>(
    value: &ConstValueDraft<'a>,
    target: &'a Type,
    source_type: impl FnOnce() -> &'a Type,
) -> Result<Option<ConstValueDraft<'a>>, BadAlloc> {
    if Binary128Type(target) {
        let mut result = binary128::Bits::default();
        if value.kind == ValueKind::Binary128 {
            result = binary128_bits(value);
        } else if value.kind == ValueKind::Floating {
            if !crate::compat::cpp_try!(binary128::from_host(value.floating().value, &mut result)) {
                return Ok(None);
            }
        } else if value.kind == ValueKind::Integer {
            let mut kind = IntegralKind::new(0, false, false, false);
            if !IntegralKindOf(source_type(), &mut kind) {
                return Ok(None);
            }
            let mut integer = if kind.bits > 64 {
                (WideBits::from(value.high_bits()) << 64) | WideBits::from(value.bits())
            } else if kind.is_signed {
                value.bits() as i64 as i128 as WideBits
            } else {
                WideBits::from(value.bits())
            };
            let sign = kind.is_signed && (integer >> 127) != 0;
            if sign {
                integer = (!integer).wrapping_add(1);
            }
            if !crate::compat::cpp_try!(binary128::from_integer(
                sign,
                binary128::Bits {
                    low: integer as u64,
                    high: (integer >> 64) as u64
                },
                &mut result,
            )) {
                return Ok(None);
            }
        } else {
            return Ok(None);
        }
        return Ok(Some(Binary128Value(Some(target), result.low, result.high)));
    }
    if value.kind != ValueKind::Binary128 {
        return Ok(None);
    }
    let mut integral = IntegralKind::new(0, false, false, false);
    if IntegralKindOf(target, &mut integral) {
        let mut result = binary128::Bits::default();
        if !binary128::to_integer(
            binary128_bits(value),
            integral.bits,
            integral.is_signed,
            &mut result,
        ) {
            return Ok(None);
        }
        return Ok(Some(if integral.bits > 64 {
            WideValue(
                target,
                (WideBits::from(result.high) << 64) | WideBits::from(result.low),
            )
        } else {
            IntegerValue(Some(target), ConvertIntegral(result.low, integral))
        }));
    }
    if target.kind != TypeKind::Fundamental {
        return Ok(None);
    }
    let representation =
        FloatingRepresentationForTarget(target.fundamental, target.layout_flags.target());
    let (precision, maximum) = match representation {
        FundamentalType::Float16 => (11, 15),
        FundamentalType::Float => (24, 127),
        FundamentalType::Double => (53, 1023),
        FundamentalType::LongDouble => (64, 16383),
        FundamentalType::BFloat16 => (8, 127),
        _ => return Ok(None),
    };
    let mut result = LongDouble::from_words(0, 0);
    if !binary128::to_host(binary128_bits(value), precision, maximum, &mut result) {
        return Ok(None);
    }
    Ok(Some(crate::compat::cpp_try!(FloatingValue(target, result))))
}

pub(super) fn binary128_fits<'a>(
    value: &ConstValueDraft<'a>,
    target: &'a Type,
) -> Result<bool, BadAlloc> {
    if value.kind != ValueKind::Binary128 {
        return Ok(false);
    }
    let representation =
        FloatingRepresentationForTarget(target.fundamental, target.layout_flags.target());
    if representation == FundamentalType::Float16 || representation == FundamentalType::BFloat16 {
        let mut rounded = LongDouble::from_words(0, 0);
        return Ok(binary128::to_host(
            binary128_bits(value),
            if representation == FundamentalType::Float16 {
                11
            } else {
                8
            },
            if representation == FundamentalType::Float16 {
                15
            } else {
                127
            },
            &mut rounded,
        ));
    }
    // This branch already selected the binary128 representation. Its
    // conversion has no demand for an integer source type.
    let converted = crate::compat::cpp_try!(convert_binary128(value, target, || unreachable!()));
    Ok(converted.is_some())
}

pub(super) fn binary128_operation<'a>(
    operation: TokenKind,
    r#type: Option<&'a Type>,
    left: &ConstValueDraft<'a>,
    right: &ConstValueDraft<'a>,
) -> Result<Option<ConstValueDraft<'a>>, BadAlloc> {
    let op = match operation {
        TokenKind::OP_PLUS => binary128::Operation::Add,
        TokenKind::OP_MINUS => binary128::Operation::Subtract,
        TokenKind::OP_STAR => binary128::Operation::Multiply,
        TokenKind::OP_DIV => binary128::Operation::Divide,
        _ => return Ok(None),
    };
    let mut value = binary128::Bits::default();
    let calculated =
        binary128::calculate(op, binary128_bits(left), binary128_bits(right), &mut value);
    if !crate::compat::cpp_try!(calculated) {
        return Ok(None);
    }
    Ok(Some(Binary128Value(r#type, value.low, value.high)))
}

pub(super) fn binary128_comparison(
    operation: TokenKind,
    left: &ConstValueDraft<'_>,
    right: &ConstValueDraft<'_>,
) -> bool {
    let order = binary128::compare(binary128_bits(left), binary128_bits(right));
    match operation {
        TokenKind::OP_EQ => order == 0,
        TokenKind::OP_NE => order != 0,
        TokenKind::OP_LT => order == -1,
        TokenKind::OP_GT => order == 1,
        TokenKind::OP_LE => order == -1 || order == 0,
        _ => order == 0 || order == 1,
    }
}
