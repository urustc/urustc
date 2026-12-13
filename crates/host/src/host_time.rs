//! Pinned glibc time_t and the opaque localtime/asctime records.
use std::ffi::{CStr, c_char, c_void};
use std::ptr::NonNull;
use std::sync::{Mutex, MutexGuard};

static CLOCK: Mutex<()> = Mutex::new(());

/// The host's current local timestamp, lent until the next clock conversion.
/// Holding this value serializes other calls to this interface.
pub struct LocalStamp {
    stamp: NonNull<c_char>,
    _clock: MutexGuard<'static, ()>,
}

impl LocalStamp {
    /// The bytes of the original asctime result, including its newline.
    pub fn as_bytes(&self) -> &[u8] {
        // SAFETY: a successful asctime returns a static terminated string.
        // CLOCK is held by self, so no other conversion through this
        // interface can overwrite the buffer while these bytes are borrowed.
        unsafe { CStr::from_ptr(self.stamp.as_ptr()) }.to_bytes()
    }
}

pub fn local_stamp() -> LocalStamp {
    let clock = CLOCK.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: time accepts a null optional output. time_t is i64 on this host.
    let now = unsafe { time(std::ptr::null_mut()) };
    // SAFETY: now is initialized and held through localtime. Consume only a
    // valid tm, under the same lock, before any other clock conversion.
    let stamp = unsafe {
        let tm = localtime(&now);
        assert!(!tm.is_null(), "host localtime failed");
        asctime(tm)
    };
    let stamp = NonNull::new(stamp).expect("host asctime failed");
    LocalStamp {
        stamp,
        _clock: clock,
    }
}

// SAFETY: exact pinned glibc ABI; tm remains opaque and is never dereferenced.
unsafe extern "C" {
    fn time(out: *mut i64) -> i64;
    fn localtime(now: *const i64) -> *mut c_void;
    fn asctime(tm: *const c_void) -> *mut c_char;
}
