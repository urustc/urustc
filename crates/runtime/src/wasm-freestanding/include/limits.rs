//! Target header bytes from dev/runtime/wasm-freestanding/include/limits.h.

pub(super) const HEADER: (&str, &[u8]) = (
    "limits.h",
    br###"#include_next <limits.h>

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L && !defined(__STDC_VERSION_LIMITS_H__)
#define __STDC_VERSION_LIMITS_H__ 202311L
#endif
"###,
);
