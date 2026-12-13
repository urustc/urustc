//! Target header bytes from dev/runtime/wasi-c23/stdio/variadic.h.

pub(super) const HEADER: (&str, &[u8]) = (
    "variadic.h",
    br###"#ifndef CPPGM_WASI_STDIO_VARIADIC_H
#define CPPGM_WASI_STDIO_VARIADIC_H

#include <stdarg.h>

#define VARIADIC(name, parameters, call) \
	int name parameters \
	{ \
		va_list arguments; \
		va_start(arguments, format); \
		int result = call; \
		va_end(arguments); \
		return result; \
	}

#endif
"###,
);
