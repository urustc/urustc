//! Pinned host C++ process-destructor registration, without C++ implementation.
use std::ffi::{c_int, c_void};
// SAFETY: exact glibc __cxa_atexit ABI. Registrations contain a process-lifetime
// function pointer, opaque argument and null DSO identity (executable teardown).
unsafe extern "C" {
    fn __cxa_atexit(
        callback: extern "C" fn(*mut c_void),
        argument: *mut c_void,
        dso: *mut c_void,
    ) -> c_int;
}
/// Register an executable-owned C-ABI callback with an opaque integer tag.
#[inline]
pub fn register(callback: extern "C" fn(*mut c_void), tag: usize) {
    // SAFETY: safe C-ABI function pointers accept the opaque argument and do
    // not unwind through C. No borrowed storage is passed. Registered safe function
    // pointers remain callable through executable teardown. No DSO is needed.
    // Like the source's compiler-generated registration, ignore the host result.
    unsafe {
        __cxa_atexit(callback, tag as *mut c_void, std::ptr::null_mut());
    }
}
