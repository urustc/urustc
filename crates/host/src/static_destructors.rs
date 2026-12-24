//! Register callbacks against the image that owns their code.
use std::cell::RefCell;
use std::ffi::{c_int, c_void};
use std::mem::ManuallyDrop;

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

type Callback = (extern "C" fn(*mut c_void), usize);

thread_local! {
    /// What the current worker thread runs as it ends; none on a thread
    /// that is not a worker. It has no destructor of its own: one would keep
    /// a shared library loaded for as long as the thread lives.
    static AT_END: RefCell<ManuallyDrop<Option<Vec<Callback>>>> =
        const { RefCell::new(ManuallyDrop::new(None)) };
}

/// Runs `work` on a worker thread. A callback registered meanwhile releases
/// that thread's own storage, so it runs here, once `work` is over.
pub fn on_worker<R>(work: impl FnOnce() -> R) -> R {
    struct Registered;
    impl Drop for Registered {
        fn drop(&mut self) {
            let callbacks = AT_END.with(|at_end| at_end.borrow_mut().take());
            for (callback, tag) in callbacks.into_iter().flatten().rev() {
                callback(tag as *mut c_void);
            }
        }
    }
    AT_END.with(|at_end| **at_end.borrow_mut() = Some(Vec::new()));
    let _registered = Registered;
    work()
}

/// Register a callback defined in the same linked image as this function.
pub fn register(callback: extern "C" fn(*mut c_void), tag: usize) {
    let of_worker = AT_END.with(|at_end| {
        let mut at_end = at_end.borrow_mut();
        at_end
            .as_mut()
            .map(|callbacks| callbacks.push((callback, tag)))
            .is_some()
    });
    if of_worker {
        return;
    }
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
