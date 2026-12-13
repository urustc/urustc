//! Borrow the host argv without collecting/copying it. Per-argument std::string
//! construction remains in the mapped HasBatchStdinArg loop, including failures.

use std::ffi::{CStr, c_char, c_int};

pub struct Arguments<'a> {
    pointers: &'a [*const c_char],
    count: c_int,
}

impl<'a> Arguments<'a> {
    /// # Safety
    /// When argc is nonpositive, argv may be null and is not read. This retains
    /// signed C++ loop bounds even after an explicit size_t-to-int narrowing.
    /// Otherwise argv must be nonnull, aligned, and point to argc initialized
    /// pointer slots in one allocation, valid for 'a and within isize::MAX bytes.
    /// Each slot must name a NUL-terminated immutable string valid for 'a. No
    /// string or pointer slot may be mutated during this borrow. The C process
    /// entry satisfies this.
    pub unsafe fn from_raw(argc: c_int, argv: *const *const c_char) -> Self {
        Self {
            count: argc,
            pointers: if argc <= 0 {
                &[]
            } else {
                // SAFETY: caller supplies a nonnull aligned array of argc
                // initialized pointer slots in one allocation, within isize::MAX
                // bytes, live and immutable for 'a. No mutable references form.
                unsafe { std::slice::from_raw_parts(argv, argc as usize) }
            },
        }
    }
    pub fn len(&self) -> usize {
        self.pointers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pointers.is_empty()
    }
    pub fn argc(&self) -> c_int {
        self.count
    }
    pub fn get(&self, index: usize) -> &CStr {
        // SAFETY: from_raw's contract guarantees the indexed pointer names an
        // immutable terminated string for 'a; safe indexing checks the bound.
        unsafe { CStr::from_ptr(self.pointers[index]) }
    }
}
