//! Exact IEEE 754 binary arithmetic on encoded bits, for the float
//! formats the host cannot compute: `f16` and `f128` constants (PA26
//! `primitive-constants/float-wide-bounds`), whose LowIR values are their
//! bits ([`crate::lower`]'s constant evaluation).
//!
//! A finite operand is `mant * 2^exp`. Addition and subtraction align
//! both to the smaller exponent, multiplication multiplies the
//! significands, division keeps the ratio; each exact result is rounded
//! once to nearest with ties to even ([`super::float::round_ratio`]). A
//! NaN result is the format's positive quiet NaN; infinities and signed
//! zeros follow IEEE 754 (an exact zero sum is `+0` unless both addends
//! are `-0`). The remainder is not provided.

use std::cmp::Ordering;

use super::FloatTy;
use super::float::{Big, F16, F32, F64, F128, Format, round_ratio};

/// A decoded operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Nan,
    /// An infinity, negative when `true`.
    Inf(bool),
    /// `(-1)^neg * mant * 2^exp`; a zero has `mant == 0`.
    Finite {
        neg: bool,
        exp: i64,
        mant: u128,
    },
}

/// A binary arithmetic operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

fn format(ty: FloatTy) -> &'static Format {
    match ty {
        FloatTy::F16 => &F16,
        FloatTy::F32 => &F32,
        FloatTy::F64 => &F64,
        FloatTy::F128 => &F128,
    }
}

fn sign_bit(f: &Format) -> u128 {
    1 << (f.precision + f.exponent_bits - 1)
}

fn decode(bits: u128, f: &Format) -> Class {
    let fraction_bits = f.precision - 1;
    let neg = bits & sign_bit(f) != 0;
    let biased = (bits >> fraction_bits) & ((1 << f.exponent_bits) - 1);
    let fraction = bits & ((1 << fraction_bits) - 1);
    let all_ones = (1 << f.exponent_bits) - 1;
    let unit = f.emin() - (f.p() - 1);
    match (biased, fraction) {
        (b, 0) if b == all_ones => Class::Inf(neg),
        (b, _) if b == all_ones => Class::Nan,
        (0, _) => Class::Finite {
            neg,
            exp: unit,
            mant: fraction,
        },
        (b, _) => Class::Finite {
            neg,
            exp: b as i64 - f.emax() - (f.p() - 1),
            mant: fraction | 1 << fraction_bits,
        },
    }
}

fn nan(f: &Format) -> u128 {
    f.infinity() | 1 << (f.precision - 2)
}

fn signed(bits: u128, neg: bool, f: &Format) -> u128 {
    if neg { bits | sign_bit(f) } else { bits }
}

/// The bits of `(-1)^neg * num / den * 2^exp` in `f`.
fn rounded(neg: bool, (num, den): (Big, Big), exp: i64, f: &Format) -> u128 {
    if num.is_zero() {
        return signed(0, neg, f);
    }
    signed(round_ratio(num, den, exp, f), neg, f)
}

/// `x op y` over operands of type `ty`, as bits.
pub fn binary(op: Op, x: u128, y: u128, ty: FloatTy) -> u128 {
    let f = format(ty);
    let (a, b) = (decode(x, f), decode(y, f));
    let (a, b) = match (a, b) {
        (Class::Nan, _) | (_, Class::Nan) => return nan(f),
        pair => pair,
    };
    match op {
        Op::Add | Op::Sub => {
            let b = match (op, b) {
                (Op::Sub, Class::Inf(n)) => Class::Inf(!n),
                (Op::Sub, Class::Finite { neg, exp, mant }) => Class::Finite {
                    neg: !neg,
                    exp,
                    mant,
                },
                (_, b) => b,
            };
            add(a, b, f)
        }
        Op::Mul => match (a, b) {
            (Class::Inf(_), Class::Finite { mant: 0, .. })
            | (Class::Finite { mant: 0, .. }, Class::Inf(_)) => nan(f),
            (Class::Inf(p), Class::Inf(q))
            | (Class::Inf(p), Class::Finite { neg: q, .. })
            | (Class::Finite { neg: p, .. }, Class::Inf(q)) => signed(f.infinity(), p != q, f),
            (
                Class::Finite {
                    neg: p,
                    exp: e,
                    mant: m,
                },
                Class::Finite {
                    neg: q,
                    exp: g,
                    mant: n,
                },
            ) => rounded(p != q, (Big::product(m, n), Big::wide(1)), e + g, f),
            _ => nan(f),
        },
        Op::Div => match (a, b) {
            (Class::Inf(_), Class::Inf(_)) => nan(f),
            (Class::Finite { mant: 0, .. }, Class::Finite { mant: 0, .. }) => nan(f),
            (Class::Inf(p), Class::Finite { neg: q, .. }) => signed(f.infinity(), p != q, f),
            (Class::Finite { neg: p, .. }, Class::Inf(q)) => signed(0, p != q, f),
            (
                Class::Finite { neg: p, .. },
                Class::Finite {
                    neg: q, mant: 0, ..
                },
            ) => signed(f.infinity(), p != q, f),
            (
                Class::Finite {
                    neg: p,
                    exp: e,
                    mant: m,
                },
                Class::Finite {
                    neg: q,
                    exp: g,
                    mant: n,
                },
            ) => rounded(p != q, (Big::wide(m), Big::wide(n)), e - g, f),
            _ => nan(f),
        },
    }
}

/// The rounded sum of `a` and `b` (neither a NaN).
fn add(a: Class, b: Class, f: &Format) -> u128 {
    match (a, b) {
        (Class::Inf(p), Class::Inf(q)) if p != q => nan(f),
        (Class::Inf(n), _) | (_, Class::Inf(n)) => signed(f.infinity(), n, f),
        (
            Class::Finite {
                neg: p,
                exp: e,
                mant: m,
            },
            Class::Finite {
                neg: q,
                exp: g,
                mant: n,
            },
        ) => {
            if m == 0 && n == 0 {
                return signed(0, p && q, f);
            }
            // Both scaled to the smaller exponent.
            let low = e.min(g);
            let (mut x, mut y) = (Big::wide(m), Big::wide(n));
            x.shl((e - low) as u64);
            y.shl((g - low) as u64);
            if p == q {
                x.add_assign(&y);
                return rounded(p, (x, Big::wide(1)), low, f);
            }
            match x.cmp(&y) {
                Ordering::Equal => 0,
                Ordering::Greater => {
                    x.sub_assign(&y);
                    rounded(p, (x, Big::wide(1)), low, f)
                }
                Ordering::Less => {
                    y.sub_assign(&x);
                    rounded(q, (y, Big::wide(1)), low, f)
                }
            }
        }
        _ => nan(f),
    }
}

/// How `x` compares with `y` (both of type `ty`); `None` when either is a
/// NaN.
pub fn compare(x: u128, y: u128, ty: FloatTy) -> Option<Ordering> {
    let f = format(ty);
    let key = |c: Class| -> Option<(i8, i64, u128)> {
        Some(match c {
            Class::Nan => return None,
            Class::Inf(neg) => (if neg { -2 } else { 2 }, 0, 0),
            Class::Finite { mant: 0, .. } => (0, 0, 0),
            Class::Finite { neg, exp, mant } => {
                // A normalized magnitude: its top bit's exponent first.
                let top = exp + 127 - i64::from(mant.leading_zeros());
                (if neg { -1 } else { 1 }, top, mant << mant.leading_zeros())
            }
        })
    };
    let (a, b) = (key(decode(x, f))?, key(decode(y, f))?);
    let magnitude = (a.1, a.2).cmp(&(b.1, b.2));
    Some(match a.0.cmp(&b.0) {
        Ordering::Equal if a.0 < 0 => magnitude.reverse(),
        Ordering::Equal if a.0 == 1 => magnitude,
        other => other,
    })
}

/// Float bits `x` of type `from` as type `to`, rounded.
pub fn convert(x: u128, from: FloatTy, to: FloatTy) -> u128 {
    let (f, t) = (format(from), format(to));
    match decode(x, f) {
        Class::Nan => nan(t),
        Class::Inf(neg) => signed(t.infinity(), neg, t),
        Class::Finite { neg, exp, mant } => rounded(neg, (Big::wide(mant), Big::wide(1)), exp, t),
    }
}

/// Integer `magnitude` (negated when `neg`) as float type `to`, rounded.
pub fn from_int(magnitude: u128, neg: bool, to: FloatTy) -> u128 {
    let t = format(to);
    rounded(neg, (Big::wide(magnitude), Big::wide(1)), 0, t)
}

/// Float bits `x` of type `from` truncated toward zero: its magnitude
/// (saturated at `u128::MAX`) and sign; `None` for a NaN.
pub fn to_int(x: u128, from: FloatTy) -> Option<(u128, bool)> {
    match decode(x, format(from)) {
        Class::Nan => None,
        Class::Inf(neg) => Some((u128::MAX, neg)),
        Class::Finite { neg, exp, mant } => {
            let magnitude = match exp {
                e if e >= 0 && mant != 0 && e >= i64::from(mant.leading_zeros()) => u128::MAX,
                e if e >= 0 => mant << e,
                e if e <= -128 => 0,
                e => mant >> -e,
            };
            Some((magnitude, neg))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FloatTy, Op, binary, compare, convert, from_int, to_int};
    use std::cmp::Ordering;

    const H_MAX: u128 = 0x7bff;
    const Q_MAX: u128 = (0x7ffe_u128 << 112) | ((1 << 112) - 1);
    const Q_ONE: u128 = 0x3fff_u128 << 112;

    #[test]
    fn matches_the_host_formats() {
        for (a, b) in [
            (1.5f64, 2.25f64),
            (0.1, 0.2),
            (1e300, 1e300),
            (3.0, -7.0),
            (1e-310, 3e-310),
        ] {
            let (x, y) = (u128::from(a.to_bits()), u128::from(b.to_bits()));
            for (op, want) in [
                (Op::Add, a + b),
                (Op::Sub, a - b),
                (Op::Mul, a * b),
                (Op::Div, a / b),
            ] {
                assert_eq!(
                    binary(op, x, y, FloatTy::F64),
                    u128::from(want.to_bits()),
                    "{a} {op:?} {b}"
                );
            }
            assert_eq!(compare(x, y, FloatTy::F64), a.partial_cmp(&b));
            let single = convert(x, FloatTy::F64, FloatTy::F32);
            assert_eq!(single, u128::from((a as f32).to_bits()));
        }
    }

    #[test]
    fn wide_extremes() {
        // MAX * 1.0, MIN * 1.0, MAX / 3.0 (the reference's value).
        assert_eq!(binary(Op::Mul, H_MAX, 0x3c00, FloatTy::F16), H_MAX);
        let q_min = Q_MAX | 1 << 127;
        assert_eq!(binary(Op::Mul, q_min, Q_ONE, FloatTy::F128), q_min);
        let three = from_int(3, false, FloatTy::F128);
        assert_eq!(
            binary(Op::Div, Q_MAX, three, FloatTy::F128),
            170127337335513138858011222392339518805
        );
        // Overflow, NaN, the half's rounding.
        assert_eq!(binary(Op::Add, H_MAX, H_MAX, FloatTy::F16), 0x7c00);
        assert_eq!(binary(Op::Sub, 0x7c00, 0x7c00, FloatTy::F16), 0x7e00);
        assert_eq!(
            compare(Q_MAX, q_min, FloatTy::F128),
            Some(Ordering::Greater)
        );
        assert_eq!(to_int(H_MAX, FloatTy::F16), Some((65504, false)));
        assert_eq!(
            convert(H_MAX, FloatTy::F16, FloatTy::F64),
            u128::from(65504f64.to_bits())
        );
    }
}
