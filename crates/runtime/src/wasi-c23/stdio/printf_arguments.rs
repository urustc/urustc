//! Translation of dev/runtime/wasi-c23/stdio/printf_arguments.h.

use super::integer_width_h::{IntegerWidth, width_kind};
use crate::binary128_h::Bits;
use crate::compat::wasi_variadic::VaList;

pub const ALT_FORM: u32 = 1 << (b'#' - b' ');
pub const ZERO_PAD: u32 = 1 << (b'0' - b' ');
pub const LEFT_ADJ: u32 = 1 << (b'-' - b' ');
pub const PAD_POS: u32 = 1;
pub const MARK_POS: u32 = 1 << (b'+' - b' ');
pub const GROUPED: u32 = 1 << (b'\'' - b' ');
pub const FLAGMASK: u32 = ALT_FORM | ZERO_PAD | LEFT_ADJ | PAD_POS | MARK_POS | GROUPED;

pub const BARE: u8 = 0;
pub const LPRE: u8 = 1;
pub const LLPRE: u8 = 2;
pub const HPRE: u8 = 3;
pub const HHPRE: u8 = 4;
pub const BIGLPRE: u8 = 5;
pub const ZTPRE: u8 = 6;
pub const JPRE: u8 = 7;
pub const STOP: u8 = 8;
pub const PTR: u8 = 9;
pub const INT: u8 = 10;
pub const UINT: u8 = 11;
pub const ULLONG: u8 = 12;
pub const LONG: u8 = 13;
pub const ULONG: u8 = 14;
pub const SHORT: u8 = 15;
pub const USHORT: u8 = 16;
pub const CHAR: u8 = 17;
pub const UCHAR: u8 = 18;
pub const LLONG: u8 = 19;
pub const SIZET: u8 = 20;
pub const IMAX: u8 = 21;
pub const UMAX: u8 = 22;
pub const PDIFF: u8 = 23;
pub const UIPTR: u8 = 24;
pub const DBL: u8 = 25;
pub const LDBL: u8 = 26;
pub const NOARG: u8 = 27;
pub const MAXSTATE: u8 = 28;

pub const fn state_index(c: u8) -> usize {
    (c - b'A') as usize
}

pub static STATES: [[u8; state_index(b'z') + 1]; STOP as usize] = {
    let mut states = [[BARE; state_index(b'z') + 1]; STOP as usize];
    // 0: bare types
    states[0][state_index(b'd')] = INT;
    states[0][state_index(b'i')] = INT;
    states[0][state_index(b'b')] = UINT;
    states[0][state_index(b'B')] = UINT;
    states[0][state_index(b'o')] = UINT;
    states[0][state_index(b'u')] = UINT;
    states[0][state_index(b'x')] = UINT;
    states[0][state_index(b'X')] = UINT;
    states[0][state_index(b'e')] = DBL;
    states[0][state_index(b'f')] = DBL;
    states[0][state_index(b'g')] = DBL;
    states[0][state_index(b'a')] = DBL;
    states[0][state_index(b'E')] = DBL;
    states[0][state_index(b'F')] = DBL;
    states[0][state_index(b'G')] = DBL;
    states[0][state_index(b'A')] = DBL;
    states[0][state_index(b'c')] = INT;
    states[0][state_index(b'C')] = UINT;
    states[0][state_index(b's')] = PTR;
    states[0][state_index(b'S')] = PTR;
    states[0][state_index(b'p')] = UIPTR;
    states[0][state_index(b'n')] = PTR;
    states[0][state_index(b'm')] = NOARG;
    states[0][state_index(b'l')] = LPRE;
    states[0][state_index(b'h')] = HPRE;
    states[0][state_index(b'L')] = BIGLPRE;
    states[0][state_index(b'z')] = ZTPRE;
    states[0][state_index(b'j')] = JPRE;
    states[0][state_index(b't')] = ZTPRE;
    // 1: l-prefixed
    states[1][state_index(b'd')] = LONG;
    states[1][state_index(b'i')] = LONG;
    states[1][state_index(b'b')] = ULONG;
    states[1][state_index(b'B')] = ULONG;
    states[1][state_index(b'o')] = ULONG;
    states[1][state_index(b'u')] = ULONG;
    states[1][state_index(b'x')] = ULONG;
    states[1][state_index(b'X')] = ULONG;
    states[1][state_index(b'e')] = DBL;
    states[1][state_index(b'f')] = DBL;
    states[1][state_index(b'g')] = DBL;
    states[1][state_index(b'a')] = DBL;
    states[1][state_index(b'E')] = DBL;
    states[1][state_index(b'F')] = DBL;
    states[1][state_index(b'G')] = DBL;
    states[1][state_index(b'A')] = DBL;
    states[1][state_index(b'c')] = UINT;
    states[1][state_index(b's')] = PTR;
    states[1][state_index(b'n')] = PTR;
    states[1][state_index(b'l')] = LLPRE;
    // 2: ll-prefixed
    states[2][state_index(b'd')] = LLONG;
    states[2][state_index(b'i')] = LLONG;
    states[2][state_index(b'b')] = ULLONG;
    states[2][state_index(b'B')] = ULLONG;
    states[2][state_index(b'o')] = ULLONG;
    states[2][state_index(b'u')] = ULLONG;
    states[2][state_index(b'x')] = ULLONG;
    states[2][state_index(b'X')] = ULLONG;
    states[2][state_index(b'n')] = PTR;
    // 3: h-prefixed
    states[3][state_index(b'd')] = SHORT;
    states[3][state_index(b'i')] = SHORT;
    states[3][state_index(b'b')] = USHORT;
    states[3][state_index(b'B')] = USHORT;
    states[3][state_index(b'o')] = USHORT;
    states[3][state_index(b'u')] = USHORT;
    states[3][state_index(b'x')] = USHORT;
    states[3][state_index(b'X')] = USHORT;
    states[3][state_index(b'n')] = PTR;
    states[3][state_index(b'h')] = HHPRE;
    // 4: hh-prefixed
    states[4][state_index(b'd')] = CHAR;
    states[4][state_index(b'i')] = CHAR;
    states[4][state_index(b'b')] = UCHAR;
    states[4][state_index(b'B')] = UCHAR;
    states[4][state_index(b'o')] = UCHAR;
    states[4][state_index(b'u')] = UCHAR;
    states[4][state_index(b'x')] = UCHAR;
    states[4][state_index(b'X')] = UCHAR;
    states[4][state_index(b'n')] = PTR;
    // 5: L-prefixed
    states[5][state_index(b'e')] = LDBL;
    states[5][state_index(b'f')] = LDBL;
    states[5][state_index(b'g')] = LDBL;
    states[5][state_index(b'a')] = LDBL;
    states[5][state_index(b'E')] = LDBL;
    states[5][state_index(b'F')] = LDBL;
    states[5][state_index(b'G')] = LDBL;
    states[5][state_index(b'A')] = LDBL;
    states[5][state_index(b'n')] = PTR;
    // 6: z- or t-prefixed (assumed to be same size)
    states[6][state_index(b'd')] = PDIFF;
    states[6][state_index(b'i')] = PDIFF;
    states[6][state_index(b'b')] = SIZET;
    states[6][state_index(b'B')] = SIZET;
    states[6][state_index(b'o')] = SIZET;
    states[6][state_index(b'u')] = SIZET;
    states[6][state_index(b'x')] = SIZET;
    states[6][state_index(b'X')] = SIZET;
    states[6][state_index(b'n')] = PTR;
    // 7: j-prefixed
    states[7][state_index(b'd')] = IMAX;
    states[7][state_index(b'i')] = IMAX;
    states[7][state_index(b'b')] = UMAX;
    states[7][state_index(b'B')] = UMAX;
    states[7][state_index(b'o')] = UMAX;
    states[7][state_index(b'u')] = UMAX;
    states[7][state_index(b'x')] = UMAX;
    states[7][state_index(b'X')] = UMAX;
    states[7][state_index(b'n')] = PTR;
    states
};

pub fn out_of_bounds(c: u32) -> bool {
    c.wrapping_sub(u32::from(b'A')) > u32::from(b'z' - b'A')
}

#[derive(Clone, Copy)]
pub enum Arg {
    Integer(u64),
    Float(Bits),
    Pointer(u32),
}

pub fn pop_arg(arg: &mut Option<Arg>, r#type: i32, ap: &mut VaList<'_>) {
    let value = match u8::try_from(r#type) {
        Ok(PTR) => Arg::Pointer(u32::from_le_bytes(ap.take())),
        Ok(INT) => Arg::Integer(i32::from_le_bytes(ap.take()) as u64),
        Ok(UINT) => Arg::Integer(u32::from_le_bytes(ap.take()) as u64),
        Ok(LONG) => Arg::Integer(i32::from_le_bytes(ap.take()) as u64),
        Ok(ULONG) => Arg::Integer(u32::from_le_bytes(ap.take()) as u64),
        Ok(ULLONG) => Arg::Integer(u64::from_le_bytes(ap.take())),
        Ok(SHORT) => Arg::Integer(i32::from_le_bytes(ap.take()) as i16 as u64),
        Ok(USHORT) => Arg::Integer(i32::from_le_bytes(ap.take()) as u16 as u64),
        Ok(CHAR) => Arg::Integer(i32::from_le_bytes(ap.take()) as i8 as u64),
        Ok(UCHAR) => Arg::Integer(i32::from_le_bytes(ap.take()) as u8 as u64),
        Ok(LLONG) => Arg::Integer(i64::from_le_bytes(ap.take()) as u64),
        Ok(SIZET) => Arg::Integer(u32::from_le_bytes(ap.take()) as u64),
        Ok(IMAX) => Arg::Integer(i64::from_le_bytes(ap.take()) as u64),
        Ok(UMAX) => Arg::Integer(u64::from_le_bytes(ap.take())),
        Ok(PDIFF) => Arg::Integer(i32::from_le_bytes(ap.take()) as u64),
        Ok(UIPTR) => Arg::Integer(u32::from_le_bytes(ap.take()) as u64),
        Ok(DBL) => Arg::Float(extend_double(u64::from_le_bytes(ap.take()))),
        Ok(LDBL) => {
            let words = u128::from_le_bytes(ap.take());
            Arg::Float(Bits {
                low: words as u64,
                high: (words >> 64) as u64,
            })
        }
        _ => return,
    };
    *arg = Some(value);
}

pub fn width_prefix(fast: i32, width: i32) -> u32 {
    u32::from(match width_kind(fast, width) {
        IntegerWidth::Char => HHPRE,
        IntegerWidth::Short => HPRE,
        IntegerWidth::Int => BARE,
        IntegerWidth::LongLong => LLPRE,
        _ => STOP,
    })
}

pub fn store_count(dest: &mut [u8], prefix: u32, count: i32) {
    match u8::try_from(prefix) {
        Ok(BARE) => dest[..4].copy_from_slice(&count.to_le_bytes()),
        Ok(LPRE) => dest[..4].copy_from_slice(&count.to_le_bytes()),
        Ok(LLPRE) => dest[..8].copy_from_slice(&i64::from(count).to_le_bytes()),
        Ok(HPRE) => dest[..2].copy_from_slice(&(count as i16).to_le_bytes()),
        Ok(HHPRE) => dest[0] = count as i8 as u8,
        Ok(ZTPRE) => dest[..4].copy_from_slice(&count.to_le_bytes()),
        Ok(JPRE) => dest[..8].copy_from_slice(&i64::from(count).to_le_bytes()),
        _ => {}
    }
}

// WASI long double is IEEE binary128. Widen the retrieved double without
// routing it through the build host's long-double format.
fn extend_double(bits: u64) -> Bits {
    const HIDDEN_BIT: u64 = 1 << 52;
    const BIAS_DIFFERENCE: u64 = 16383 - 1023;
    let sign = bits & (1 << 63);
    let mut fraction = bits & (HIDDEN_BIT - 1);
    let exponent = (bits >> 52) & 0x7ff;
    let exponent = match exponent {
        0 if fraction == 0 => 0,
        0 => {
            let shift = fraction.leading_zeros() - HIDDEN_BIT.leading_zeros();
            fraction = (fraction << shift) ^ HIDDEN_BIT;
            BIAS_DIFFERENCE + 1 - u64::from(shift)
        }
        0x7ff => 0x7fff,
        _ => exponent + BIAS_DIFFERENCE,
    };
    // 112 fraction bits in binary128 versus 52 in binary64.
    Bits {
        low: fraction << 60,
        high: sign | (exponent << 48) | (fraction >> 4),
    }
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "printf_arguments.h",
    br###"// clang-format Language: Cpp
#ifndef CPPGM_WASI_PRINTF_ARGUMENTS_H
#define CPPGM_WASI_PRINTF_ARGUMENTS_H

#include "integer_width.h"

/* Convenient bit representation for modifier flags, which all fall
 * within 31 codepoints of the space character. */

#define ALT_FORM (1U << '#' - ' ')
#define ZERO_PAD (1U << '0' - ' ')
#define LEFT_ADJ (1U << '-' - ' ')
#define PAD_POS (1U << ' ' - ' ')
#define MARK_POS (1U << '+' - ' ')
#define GROUPED (1U << '\'' - ' ')

#define FLAGMASK (ALT_FORM | ZERO_PAD | LEFT_ADJ | PAD_POS | MARK_POS | GROUPED)

/* State machine to accept length modifiers + conversion specifiers.
 * Result is 0 on failure, or an argument type to pop on success. */

enum
{
	BARE,
	LPRE,
	LLPRE,
	HPRE,
	HHPRE,
	BIGLPRE,
	ZTPRE,
	JPRE,
	STOP,
	PTR,
	INT,
	UINT,
	ULLONG,
	LONG,
	ULONG,
	SHORT,
	USHORT,
	CHAR,
	UCHAR,
	LLONG,
	SIZET,
	IMAX,
	UMAX,
	PDIFF,
	UIPTR,
	DBL,
	LDBL,
	NOARG,
	MAXSTATE
};

#define S(x) [(x) - 'A']

static const unsigned char states[]['z' - 'A' + 1] = { {
														   /* 0: bare types */
														   S('d') = INT,
														   S('i') = INT,
														   S('b') = UINT,
														   S('B') = UINT,
														   S('o') = UINT,
														   S('u') = UINT,
														   S('x') = UINT,
														   S('X') = UINT,
														   S('e') = DBL,
														   S('f') = DBL,
														   S('g') = DBL,
														   S('a') = DBL,
														   S('E') = DBL,
														   S('F') = DBL,
														   S('G') = DBL,
														   S('A') = DBL,
														   S('c') = INT,
														   S('C') = UINT,
														   S('s') = PTR,
														   S('S') = PTR,
														   S('p') = UIPTR,
														   S('n') = PTR,
														   S('m') = NOARG,
														   S('l') = LPRE,
														   S('h') = HPRE,
														   S('L') = BIGLPRE,
														   S('z') = ZTPRE,
														   S('j') = JPRE,
														   S('t') = ZTPRE,
													   },
	{
		/* 1: l-prefixed */
		S('d') = LONG,
		S('i') = LONG,
		S('b') = ULONG,
		S('B') = ULONG,
		S('o') = ULONG,
		S('u') = ULONG,
		S('x') = ULONG,
		S('X') = ULONG,
		S('e') = DBL,
		S('f') = DBL,
		S('g') = DBL,
		S('a') = DBL,
		S('E') = DBL,
		S('F') = DBL,
		S('G') = DBL,
		S('A') = DBL,
		S('c') = UINT,
		S('s') = PTR,
		S('n') = PTR,
		S('l') = LLPRE,
	},
	{
		/* 2: ll-prefixed */
		S('d') = LLONG,
		S('i') = LLONG,
		S('b') = ULLONG,
		S('B') = ULLONG,
		S('o') = ULLONG,
		S('u') = ULLONG,
		S('x') = ULLONG,
		S('X') = ULLONG,
		S('n') = PTR,
	},
	{
		/* 3: h-prefixed */
		S('d') = SHORT,
		S('i') = SHORT,
		S('b') = USHORT,
		S('B') = USHORT,
		S('o') = USHORT,
		S('u') = USHORT,
		S('x') = USHORT,
		S('X') = USHORT,
		S('n') = PTR,
		S('h') = HHPRE,
	},
	{
		/* 4: hh-prefixed */
		S('d') = CHAR,
		S('i') = CHAR,
		S('b') = UCHAR,
		S('B') = UCHAR,
		S('o') = UCHAR,
		S('u') = UCHAR,
		S('x') = UCHAR,
		S('X') = UCHAR,
		S('n') = PTR,
	},
	{
		/* 5: L-prefixed */
		S('e') = LDBL,
		S('f') = LDBL,
		S('g') = LDBL,
		S('a') = LDBL,
		S('E') = LDBL,
		S('F') = LDBL,
		S('G') = LDBL,
		S('A') = LDBL,
		S('n') = PTR,
	},
	{
		/* 6: z- or t-prefixed (assumed to be same size) */
		S('d') = PDIFF,
		S('i') = PDIFF,
		S('b') = SIZET,
		S('B') = SIZET,
		S('o') = SIZET,
		S('u') = SIZET,
		S('x') = SIZET,
		S('X') = SIZET,
		S('n') = PTR,
	},
	{
		/* 7: j-prefixed */
		S('d') = IMAX,
		S('i') = IMAX,
		S('b') = UMAX,
		S('B') = UMAX,
		S('o') = UMAX,
		S('u') = UMAX,
		S('x') = UMAX,
		S('X') = UMAX,
		S('n') = PTR,
	} };

#define OOB(x) ((unsigned)(x) - 'A' > 'z' - 'A')

union arg
{
	uintmax_t i;
	long double f;
	void* p;
};

static void pop_arg(union arg* arg, int type, va_list* ap)
{
	switch (type)
	{
	case PTR:
		arg->p = va_arg(*ap, void*);
		break;
	case INT:
		arg->i = va_arg(*ap, int);
		break;
	case UINT:
		arg->i = va_arg(*ap, unsigned int);
		break;
	case LONG:
		arg->i = va_arg(*ap, long);
		break;
	case ULONG:
		arg->i = va_arg(*ap, unsigned long);
		break;
	case ULLONG:
		arg->i = va_arg(*ap, unsigned long long);
		break;
	case SHORT:
		arg->i = (short)va_arg(*ap, int);
		break;
	case USHORT:
		arg->i = (unsigned short)va_arg(*ap, int);
		break;
	case CHAR:
		arg->i = (signed char)va_arg(*ap, int);
		break;
	case UCHAR:
		arg->i = (unsigned char)va_arg(*ap, int);
		break;
	case LLONG:
		arg->i = va_arg(*ap, long long);
		break;
	case SIZET:
		arg->i = va_arg(*ap, size_t);
		break;
	case IMAX:
		arg->i = va_arg(*ap, intmax_t);
		break;
	case UMAX:
		arg->i = va_arg(*ap, uintmax_t);
		break;
	case PDIFF:
		arg->i = va_arg(*ap, ptrdiff_t);
		break;
	case UIPTR:
		arg->i = (uintptr_t)va_arg(*ap, void*);
		break;
	case DBL:
		arg->f = va_arg(*ap, double);
		break;
	case LDBL:
		arg->f = va_arg(*ap, long double);
	}
}

static unsigned width_prefix(int fast, int width)
{
	switch (width_kind(fast, width))
	{
	case WIDTH_CHAR:
		return HHPRE;
	case WIDTH_SHORT:
		return HPRE;
	case WIDTH_INT:
		return BARE;
	case WIDTH_LLONG:
		return LLPRE;
	default:
		return STOP;
	}
}

static void store_count(void* dest, unsigned prefix, int count)
{
	switch (prefix)
	{
	case BARE:
		*(int*)dest = count;
		break;
	case LPRE:
		*(long*)dest = count;
		break;
	case LLPRE:
		*(long long*)dest = count;
		break;
	case HPRE:
		*(short*)dest = count;
		break;
	case HHPRE:
		*(signed char*)dest = count;
		break;
	case ZTPRE:
		*(ptrdiff_t*)dest = count;
		break;
	case JPRE:
		*(intmax_t*)dest = count;
		break;
	}
}

#endif
"###,
);
