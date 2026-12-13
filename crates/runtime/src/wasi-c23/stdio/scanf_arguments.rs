//! Translation of dev/runtime/wasi-c23/stdio/scanf_arguments.h.

use super::integer_width_h::{IntegerWidth, width_kind};
use crate::compat::wasi_variadic::VaList;

pub const SIZE_HH: i32 = -2;
pub const SIZE_H: i32 = -1;
pub const SIZE_DEF: i32 = 0;
pub const SIZE_L: i32 = 1;
pub const SIZE_CAPITAL_L: i32 = 2;
pub const SIZE_LL: i32 = 3;
pub const SIZE_INVALID: i32 = 4;

pub fn store_int(dest: Option<&mut [u8]>, size: i32, i: u64) {
    let Some(dest) = dest else {
        return;
    };
    match size {
        SIZE_HH => dest[0] = i as i8 as u8,
        SIZE_H => dest[..2].copy_from_slice(&(i as i16).to_le_bytes()),
        SIZE_DEF => dest[..4].copy_from_slice(&(i as i32).to_le_bytes()),
        SIZE_L => dest[..4].copy_from_slice(&(i as i32).to_le_bytes()),
        SIZE_LL => dest[..8].copy_from_slice(&(i as i64).to_le_bytes()),
        _ => {}
    }
}

pub fn arg_n(ap: VaList<'_>, n: u32) -> u32 {
    let mut ap2 = ap;
    let mut i = n;
    while i > 1 {
        ap2.take::<4>();
        i -= 1;
    }
    // WASI va_end does not release resources. The copy stays local.
    u32::from_le_bytes(ap2.take())
}

pub fn width_size(fast: i32, width: i32) -> i32 {
    match width_kind(fast, width) {
        IntegerWidth::Char => SIZE_HH,
        IntegerWidth::Short => SIZE_H,
        IntegerWidth::Int => SIZE_DEF,
        IntegerWidth::LongLong => SIZE_LL,
        _ => SIZE_INVALID,
    }
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "scanf_arguments.h",
    br###"#ifndef CPPGM_WASI_SCANF_ARGUMENTS_H
#define CPPGM_WASI_SCANF_ARGUMENTS_H

#include "integer_width.h"

#define SIZE_hh -2
#define SIZE_h -1
#define SIZE_def 0
#define SIZE_l 1
#define SIZE_L 2
#define SIZE_ll 3
#define SIZE_invalid 4

static void store_int(void* dest, int size, unsigned long long i)
{
	if (!dest)
		return;
	switch (size)
	{
	case SIZE_hh:
		*(signed char*)dest = i;
		break;
	case SIZE_h:
		*(short*)dest = i;
		break;
	case SIZE_def:
		*(int*)dest = i;
		break;
	case SIZE_l:
		*(long*)dest = i;
		break;
	case SIZE_ll:
		*(long long*)dest = i;
		break;
	}
}

static void* arg_n(va_list ap, unsigned int n)
{
	void* p;
	unsigned int i;
	va_list ap2;
	va_copy(ap2, ap);
	for (i = n; i > 1; i--)
		va_arg(ap2, void*);
	p = va_arg(ap2, void*);
	va_end(ap2);
	return p;
}

static int width_size(int fast, int width)
{
	switch (width_kind(fast, width))
	{
	case WIDTH_CHAR:
		return SIZE_hh;
	case WIDTH_SHORT:
		return SIZE_h;
	case WIDTH_INT:
		return SIZE_def;
	case WIDTH_LLONG:
		return SIZE_ll;
	default:
		return SIZE_invalid;
	}
}

unsigned long long __cppgm_c23_scan_integer(FILE*, unsigned);

#endif
"###,
);
