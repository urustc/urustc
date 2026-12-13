//! Translation of dev/runtime/wasi-c23/math_error.h.

use crate::binary128_h::Bits;

// Values from the WASI SDK errno ABI.
const EDOM: i32 = 18;
const ERANGE: i32 = 68;

#[inline]
pub fn math_domain_error(errno: &mut i32) -> f32 {
    *errno = EDOM;
    // The WASI C build folds the SDK's (0.0f / 0.0f) spelling of NAN.
    f32::from_bits(0xffc0_0000)
}

#[inline]
pub fn math_range_error(errno: &mut i32) -> f32 {
    *errno = ERANGE;
    f32::INFINITY
}

/// Use when finite inputs can produce infinity solely by overflow.
#[inline]
pub fn math_quad_overflow(result: Bits, errno: &mut i32) -> Bits {
    if result.high & 0x7fff_ffff_ffff_ffff == 0x7fff_0000_0000_0000 && result.low == 0 {
        *errno = ERANGE;
    }
    result
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "math_error.h",
    br###"#ifndef CPPGM_WASI_MATH_ERROR_H
#define CPPGM_WASI_MATH_ERROR_H

#include <errno.h>
#include <math.h>

static inline float math_domain_error(void)
{
	errno = EDOM;
	return NAN;
}

static inline float math_range_error(void)
{
	errno = ERANGE;
	return INFINITY;
}

// Use only when finite inputs can produce infinity solely by overflow.
static inline long double math_quad_overflow(long double result)
{
	if (isinf(result))
		errno = ERANGE;
	return result;
}

#endif
"###,
);
