//! Translation of dev/runtime/wasi-c23/math_float_round.h.

const binary64_fraction_bits: u32 = f64::MANTISSA_DIGITS - 1;
const binary64_bias: i32 = f64::MAX_EXP - 1;
const float_fraction_drop: u32 = f64::MANTISSA_DIGITS - f32::MANTISSA_DIGITS;
const float_min_normal: u32 = (binary64_bias + f32::MIN_EXP - 1) as u32;
const float_min_midpoint: u32 = float_min_normal - f32::MANTISSA_DIGITS;

#[inline]
pub fn float_normal_midpoint(word: u64) -> bool {
    let halfway = 1u64 << (float_fraction_drop - 1);
    (word & (2 * halfway - 1)) == halfway
}

// A float subnormal has the same spacing throughout its binade range.
#[inline]
pub fn float_midpoint(word: u64, exponent: u32) -> bool {
    if exponent >= float_min_normal {
        return float_normal_midpoint(word);
    }
    if exponent < float_min_midpoint {
        return false;
    }
    let shift = float_fraction_drop + float_min_normal - exponent;
    let halfway = 1u64 << (shift - 1);
    let implicit_bit = 1u64 << binary64_fraction_bits;
    let significand = (word & (implicit_bit - 1)) | implicit_bit;
    (significand & (2 * halfway - 1)) == halfway
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "math_float_round.h",
    br###"#ifndef CPPGM_WASI_MATH_FLOAT_ROUND_H
#define CPPGM_WASI_MATH_FLOAT_ROUND_H

#include <float.h>
#include <stdint.h>

static_assert(sizeof(float) == 4 && FLT_MANT_DIG == 24 && FLT_MIN_EXP == -125 && FLT_MAX_EXP == 128);
static_assert(sizeof(double) == 8 && DBL_MANT_DIG == 53 && DBL_MAX_EXP == 1024 && FLT_EVAL_METHOD == 0);

enum
{
	binary64_fraction_bits = DBL_MANT_DIG - 1,
	binary64_bias = DBL_MAX_EXP - 1,
	float_fraction_drop = DBL_MANT_DIG - FLT_MANT_DIG,
	float_min_normal = binary64_bias + FLT_MIN_EXP - 1,
	float_min_midpoint = float_min_normal - FLT_MANT_DIG
};

union binary64
{
	double value;
	uint64_t bits;
};

static inline bool float_normal_midpoint(uint64_t word)
{
	const uint64_t halfway = UINT64_C(1) << (float_fraction_drop - 1);
	return (word & (2 * halfway - 1)) == halfway;
}

// A float subnormal has the same spacing throughout its binade range.
static inline bool float_midpoint(uint64_t word, unsigned exponent)
{
	if (exponent >= float_min_normal)
		return float_normal_midpoint(word);
	if (exponent < float_min_midpoint)
		return false;
	const unsigned shift = float_fraction_drop + float_min_normal - exponent;
	const uint64_t halfway = UINT64_C(1) << (shift - 1);
	const uint64_t implicit_bit = UINT64_C(1) << binary64_fraction_bits;
	const uint64_t significand = (word & (implicit_bit - 1)) | implicit_bit;
	return (significand & (2 * halfway - 1)) == halfway;
}

#endif
"###,
);
