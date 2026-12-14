//! Bounded host integer scans with the pinned C library's numeric rules.
use std::ffi::{c_char, c_int};
use std::ptr;

// SAFETY: strtoul on LP64 and strtoull on WASI both return a 64-bit integer.
unsafe extern "C" {
    #[cfg_attr(target_os = "wasi", link_name = "strtoull")]
    fn strtoul(text: *const c_char, end: *mut *mut c_char, base: c_int) -> u64;
}

/// Base-ten strtoul with a discarded end pointer. The first zero byte
/// ends the input even if the caller supplies more bytes after it.
#[inline(always)]
pub fn unsigned_long_terminated(text: &[u8]) -> u64 {
    assert!(text.last() == Some(&0));
    // SAFETY: the borrowed slice contains a terminator, so libc cannot
    // read past it. The null end pointer suppresses writes. Base ten is
    // valid, and libc retains no pointer beyond this call.
    unsafe { strtoul(text.as_ptr().cast(), ptr::null_mut(), 10) }
}
