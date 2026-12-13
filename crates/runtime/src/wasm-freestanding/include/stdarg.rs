//! Target header bytes from dev/runtime/wasm-freestanding/include/stdarg.h.

pub(super) const HEADER: (&str, &[u8]) = (
    "stdarg.h",
    br###"// Forward each inclusion so the resource header can process partial requests.
#include_next <stdarg.h>

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L && !defined(__STDC_VERSION_STDARG_H__)
#define __STDC_VERSION_STDARG_H__ 202311L
#endif
"###,
);
