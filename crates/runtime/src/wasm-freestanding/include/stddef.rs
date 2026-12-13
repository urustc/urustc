//! Target header bytes from dev/runtime/wasm-freestanding/include/stddef.h.

pub(super) const HEADER: (&str, &[u8]) = (
    "stddef.h",
    br###"// Forward each inclusion so the resource header can process partial requests.
#include_next <stddef.h>

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L && !defined(__STDC_VERSION_STDDEF_H__)
#define __STDC_VERSION_STDDEF_H__ 202311L
#endif
"###,
);
