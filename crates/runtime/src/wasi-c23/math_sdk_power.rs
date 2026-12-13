//! Translation of dev/runtime/wasi-c23/math_sdk_power.h.

pub use super::math_error_h::{math_domain_error, math_quad_overflow, math_range_error};
pub use super::math_float_round_h::{float_midpoint, float_normal_midpoint};

#[inline]
pub fn asuint64(value: f64) -> u64 {
    value.to_bits()
}

#[inline]
pub fn asdouble(bits: u64) -> f64 {
    f64::from_bits(bits)
}

#[inline]
pub fn asuint(value: f32) -> u32 {
    value.to_bits()
}

#[inline]
pub fn asfloat(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "math_sdk_power.h",
    br###"#ifndef CPPGM_WASI_MATH_SDK_POWER_H
#define CPPGM_WASI_MATH_SDK_POWER_H
#include "math_error.h"
#include "math_float_round.h"
#define predict_false(condition) __builtin_expect((condition) != 0, 0)
static inline uint64_t asuint64(double value)
{
	return (union binary64){ .value = value }.bits;
}
static inline double asdouble(uint64_t bits)
{
	return (union binary64){ .bits = bits }.value;
}
union binary32
{
	float value;
	uint32_t bits;
};
static inline uint32_t asuint(float value)
{
	return (union binary32){ .value = value }.bits;
}
static inline float asfloat(uint32_t bits)
{
	return (union binary32){ .bits = bits }.value;
}
#define SDK_ERROR __attribute__((visibility("hidden")))
SDK_ERROR double __math_invalid(double);
SDK_ERROR double __math_divzero(uint32_t);
SDK_ERROR double __math_oflow(uint32_t);
SDK_ERROR double __math_uflow(uint32_t);
SDK_ERROR float __math_invalidf(float);
SDK_ERROR float __math_divzerof(uint32_t);
SDK_ERROR float __math_oflowf(uint32_t);
SDK_ERROR float __math_uflowf(uint32_t);
#endif
"###,
);
