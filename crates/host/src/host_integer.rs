//! Bounded host integer scans with the pinned C library's numeric rules.
use std::ffi::{c_char, c_int};
use std::ptr;

// SAFETY: pinned x86-64 Linux libc has the C ABI below; unsigned long is u64.
unsafe extern "C" {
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
