//! Target header bytes from dev/runtime/wasm-freestanding/include/stdint.h.

pub(super) const HEADER: (&str, &[u8]) = (
    "stdint.h",
    br###"#include_next <stdint.h>

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L && !defined(__STDC_VERSION_STDINT_H__)
#define __STDC_VERSION_STDINT_H__ 202311L
#endif
"###,
);
