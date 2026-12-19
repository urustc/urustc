//! Register callbacks against the image that owns their code.
use std::ffi::{c_int, c_void};

// SAFETY: The platform supplies the C++ destructor registration ABI. On ELF
// the linker startup objects define a hidden identity unique to this image.
unsafe extern "C" {
    #[cfg(target_os = "linux")]
    static __dso_handle: *mut c_void;

    fn __cxa_atexit(
        callback: extern "C" fn(*mut c_void),
        argument: *mut c_void,
        dso: *mut c_void,
    ) -> c_int;
}

/// Register a callback defined in the same linked image as this function.
#[inline]
pub fn register(callback: extern "C" fn(*mut c_void), tag: usize) {
    // The address identifies the image even for a non-PIE executable, whose
    // handle value can be null. Never read the handle or the opaque tag.
    #[cfg(target_os = "linux")]
    let image = (&raw const __dso_handle).cast_mut().cast();
    #[cfg(not(target_os = "linux"))]
    let image = std::ptr::null_mut();

    // SAFETY: The callback uses the C ABI and receives an integer tag without
    // borrowed storage. Linux unload runs its callbacks before unmapping the
    // defining image. Other hosts retain the process-lifetime registration.
    unsafe {
        __cxa_atexit(callback, tag as *mut c_void, image);
    }
}
