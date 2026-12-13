//! Resource-limit ABI of the pinned x86-64 Linux/glibc host. Only the host
//! service is imported; resource-limit policy stays in the mapped source.
use std::ffi::c_int;

#[repr(C)]
pub struct Rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}

pub const RLIMIT_STACK: c_int = 3;
pub const RLIM_INFINITY: u64 = u64::MAX;

const _: () = assert!(std::mem::size_of::<Rlimit>() == 16);
const _: () = assert!(std::mem::align_of::<Rlimit>() == 8);
const _: () = assert!(std::mem::offset_of!(Rlimit, rlim_cur) == 0);
const _: () = assert!(std::mem::offset_of!(Rlimit, rlim_max) == 8);

// SAFETY: c_int, repr(C) Rlimit and its two u64 fields match the pinned
// getrlimit ABI. Callers supply writable aligned storage for the whole record
// and read it only after a successful return. The host retains no pointer.
unsafe extern "C" {
    /// # Safety
    /// limit must point to aligned writable storage for one whole Rlimit.
    /// Read that storage only on success; the host retains no pointer.
    pub fn getrlimit(resource: c_int, limit: *mut Rlimit) -> c_int;
}
#[cfg(not(miri))]
/// Read one resource limit, or return None if the host call fails.
#[inline]
pub fn read_limit(resource: c_int) -> Option<Rlimit> {
    // Miri does not model getrlimit: report no limit, which callers handle
    // (the parser's stack budget falls back to its default).
    #[cfg(miri)]
    {
        let _ = resource;
        None
    }
    #[cfg(not(miri))]
    {
        let mut limit = std::mem::MaybeUninit::<Rlimit>::uninit();
        // SAFETY: the output is live, aligned, exclusive and large enough for
        // the host record. A zero result initializes both fields. The host
        // keeps no pointer, and on error we read none of the output.
        unsafe {
            if getrlimit(resource, limit.as_mut_ptr()) != 0 {
                return None;
            }
            Some(limit.assume_init())
        }
    }
}

/// Miri cannot call the C library's `getrlimit`. This twin exists only so
/// whole-unit tests (a syntax unit's setup and parse) can run under Miri;
/// builds other than Miri never compile it. It reports the host call as
/// failed, a result every caller already handles.
#[cfg(miri)]
#[inline]
pub fn read_limit(_resource: c_int) -> Option<Rlimit> {
    None
}
