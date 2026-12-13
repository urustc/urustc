//! Translation of dev/runtime/wasi-c23/stdio/integer_width.h.

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IntegerWidth {
    Invalid,
    Char,
    Short,
    Int,
    LongLong,
}

pub fn width_kind(fast: i32, width: i32) -> IntegerWidth {
    match width {
        8 => IntegerWidth::Char,
        16 => {
            if fast != 0 {
                IntegerWidth::Int
            } else {
                IntegerWidth::Short
            }
        }
        32 => IntegerWidth::Int,
        64 => IntegerWidth::LongLong,
        _ => IntegerWidth::Invalid,
    }
}

pub fn integer_conversion(c: u32) -> bool {
    c == u32::from(b'b')
        || c == u32::from(b'B')
        || c == u32::from(b'd')
        || c == u32::from(b'i')
        || c == u32::from(b'n')
        || c == u32::from(b'o')
        || c == u32::from(b'u')
        || c == u32::from(b'x')
        || c == u32::from(b'X')
}

// The installer preserves the target C interface and inline definitions.
pub(super) const HEADER: (&str, &[u8]) = (
    "integer_width.h",
    br###"#ifndef CPPGM_WASI_INTEGER_WIDTH_H
#define CPPGM_WASI_INTEGER_WIDTH_H

#include <stdint.h>

enum integer_width
{
	WIDTH_INVALID,
	WIDTH_CHAR,
	WIDTH_SHORT,
	WIDTH_INT,
	WIDTH_LLONG
};

/* The WASI SDK's minimum-width and exact-width types agree. The fast
   16-bit type uses int. Keep the runtime's variadic types tied to the SDK. */
static_assert(_Generic((int_fast8_t)0, signed char: 1, default: 0));
static_assert(_Generic((int_fast16_t)0, int: 1, default: 0));
static_assert(_Generic((int_fast32_t)0, int: 1, default: 0));
static_assert(_Generic((int_fast64_t)0, long long: 1, default: 0));
static_assert(_Generic((int_least8_t)0, signed char: 1, default: 0));
static_assert(_Generic((int_least16_t)0, short: 1, default: 0));
static_assert(_Generic((int_least32_t)0, int: 1, default: 0));
static_assert(_Generic((int_least64_t)0, long long: 1, default: 0));

static enum integer_width width_kind(int fast, int width)
{
	switch (width)
	{
	case 8:
		return WIDTH_CHAR;
	case 16:
		return fast ? WIDTH_INT : WIDTH_SHORT;
	case 32:
		return WIDTH_INT;
	case 64:
		return WIDTH_LLONG;
	default:
		return WIDTH_INVALID;
	}
}

static int integer_conversion(unsigned c)
{
	return c == 'b' || c == 'B' || c == 'd' || c == 'i' || c == 'n' || c == 'o' || c == 'u' || c == 'x' || c == 'X';
}

#endif
"###,
);
