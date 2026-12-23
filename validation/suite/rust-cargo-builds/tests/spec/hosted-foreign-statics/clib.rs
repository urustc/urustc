//! Functions that a dependent compiles itself read C's variables.
use std::ffi::{c_char, c_void};

unsafe extern "C" {
    static mut stdout: *mut c_void;
    static environ: *const *const c_char;
    fn fflush(file: *mut c_void) -> i32;
}

#[inline]
pub fn flush() -> i32 {
    unsafe { fflush(stdout) }
}

pub fn started<T: Default>() -> (T, bool) {
    (T::default(), unsafe { !environ.is_null() })
}
