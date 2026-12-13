// SPDX-License-Identifier: Apache-2.0
//! Shared C-ABI handle, error buffer, foreign text, and record-slice primitives.
//!
//! A C caller may read a handle's inline error buffer and pass that same
//! address back as a string argument to a later call on the same handle.
//! [`CAbiHandle`] keeps the inline error array separate from the module state
//! and accesses it only through raw pointers ([`ErrorText`],
//! [`CAbiHandle::error_ptr`]) so no Rust reference ever aliases the buffer
//! across a demand.

use std::ffi::{CStr, c_char};
use std::marker::PhantomData;
use std::ptr;

/// Fixed byte length of the NUL-terminated inline error buffer in [`CAbiHandle`].
pub const ERROR_BUFFER_LEN: usize = 1024;

/// A `#[repr(C)]` C-ABI handle pairing module state with a fixed 1024-byte
/// NUL-terminated error buffer.
///
/// Keeping `error` outside `module` lets each demand borrow `&mut module`
/// exclusively while reaching `error` only through [`ErrorText`]'s raw pointer,
/// so a C caller may pass the handle's own error buffer back as a [`Text`]
/// argument without aliasing UB.
#[repr(C)]
pub struct CAbiHandle<M> {
    pub module: M,
    pub error: [u8; ERROR_BUFFER_LEN],
}

impl<M> CAbiHandle<M> {
    /// Construct a handle with an empty (NUL-terminated) inline error buffer.
    #[inline]
    pub fn new(module: M) -> Self {
        Self {
            module,
            error: [0; ERROR_BUFFER_LEN],
        }
    }

    /// Fallibly construct a handle from a module initializer.
    #[inline]
    pub fn try_new<E>(init: impl FnOnce() -> Result<M, E>) -> Result<Self, E> {
        Ok(Self::new(init()?))
    }

    /// Return a pointer to the handle's inline NUL-terminated error buffer, or
    /// `fallback` if `handle` is null.
    ///
    /// Projects `error` through raw pointers only so later calls on the same
    /// handle may still update its bytes without aliasing UB.
    ///
    /// # Safety
    /// A nonnull `handle` must point to a live [`CAbiHandle<M>`] (cast to
    /// `*const H`) with serialized calls, and must remain live for the duration
    /// of any reads through the returned pointer.
    #[inline]
    pub unsafe fn error_ptr<H>(handle: *const H, fallback: &'static CStr) -> *const c_char {
        let handle = handle.cast::<Self>();
        if handle.is_null() {
            return fallback.as_ptr();
        }
        // SAFETY: the handle retains the terminated inline array until
        // destruction. A raw projection permits later calls to update its bytes.
        unsafe { ptr::addr_of!((*handle).error).cast() }
    }

    /// Read from `module` when `handle` is nonnull and has no recorded error;
    /// otherwise return `fallback`.
    ///
    /// # Safety
    /// A nonnull `handle` must point to a live [`CAbiHandle<M>`] (cast to
    /// `*const H`) with serialized calls. No exclusive Rust reference may cover
    /// `module` or `error` during this call.
    #[inline]
    pub unsafe fn query<H, R>(handle: *const H, fallback: R, inspect: impl FnOnce(&M) -> R) -> R {
        let handle = handle.cast::<Self>();
        if handle.is_null() {
            return fallback;
        }
        // SAFETY: a nonnull handle retains initialized error and module fields;
        // reading the first error byte via raw projection creates no reference
        // to the error array.
        unsafe {
            if ptr::addr_of!((*handle).error).cast::<u8>().read() != 0 {
                return fallback;
            }
            inspect(&(*handle).module)
        }
    }
}

/// Invoke `action` against an opaque C-ABI handle backed by [`CAbiHandle<M>`].
///
/// Returns `failure` without running `action` if `handle` is null or its inline
/// error buffer already contains a message. If `action` returns `Err(thrown)`,
/// passes the error view and `thrown` to `on_error` and returns `failure`.
///
/// # Safety
/// A nonnull `handle` must point to a live, stationary [`CAbiHandle<M>`] (cast
/// to `*mut H`), and calls on that handle must be serialized. No other Rust
/// reference may cover `module` or `error` during this call; foreign string
/// arguments may read `error` by address through [`Text`].
#[inline]
pub unsafe fn invoke_handle<H, M, R, E>(
    handle: *mut H,
    failure: R,
    action: impl FnOnce(&mut M, &mut ErrorText<'_>) -> Result<R, E>,
    on_error: impl FnOnce(&mut ErrorText<'_>, E),
) -> R {
    let handle = handle.cast::<CAbiHandle<M>>();
    if handle.is_null() {
        return failure;
    }
    // SAFETY: a live handle is stationary and calls on it are serialized. The
    // action borrows only the module state; the error array, which the C
    // caller may pass back as a string, is reached only through ErrorText.
    unsafe {
        if ptr::addr_of!((*handle).error).cast::<u8>().read() != 0 {
            return failure;
        }
        let mut error = ErrorText::new(ptr::addr_of_mut!((*handle).error));
        match action(&mut (*handle).module, &mut error) {
            Ok(result) => result,
            Err(thrown) => {
                on_error(&mut error, thrown);
                failure
            }
        }
    }
}

/// Borrow a nullable C record array as an optional Rust slice.
///
/// # Safety
/// A nonnull `data` must be properly aligned for `T` and address `count`
/// initialized records in one allocation (within `isize::MAX` bytes), readable
/// for `'a` and written by no demand during `'a`.
#[inline]
pub unsafe fn records<'a, T>(data: *const T, count: u32) -> Option<&'a [T]> {
    if data.is_null() {
        None
    } else {
        // SAFETY: the caller's contract: a nonnull `data` names `count`
        // initialized records, readable for `'a` and written by no demand.
        Some(unsafe { std::slice::from_raw_parts(data, count as usize) })
    }
}

/// The handle's error array during one demand. Invariant: the array is live
/// for `'h`, this view is its only writer, and no Rust reference covers it, so
/// foreign string arguments may read it by address while the demand runs.
pub struct ErrorText<'h> {
    text: *mut u8,
    handle: PhantomData<&'h mut [u8; ERROR_BUFFER_LEN]>,
}

impl<'h> ErrorText<'h> {
    /// # Safety
    /// `text` addresses a live error array that only this view writes for `'h`
    /// and that no Rust reference covers for `'h`.
    #[inline]
    pub unsafe fn new(text: *mut [u8; ERROR_BUFFER_LEN]) -> Self {
        Self {
            text: text.cast(),
            handle: PhantomData,
        }
    }

    /// Returns `true` if a nonzero error message is recorded in the buffer.
    #[inline]
    pub fn is_set(&self) -> bool {
        // SAFETY: ErrorText's invariant: the array is live and no reference
        // covers it.
        unsafe { self.text.read() != 0 }
    }

    /// Raw pointer to the inline NUL-terminated error buffer, without forming
    /// a Rust reference to its bytes.
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.text.cast_const()
    }

    /// `snprintf(error, sizeof error, "%s", message)`: `message` cannot overlap
    /// the array, which only a [`Text`] borrow of this view can expose, and
    /// that borrow excludes this exclusive one.
    pub fn fail(&mut self, message: &[u8]) -> bool {
        let length = message
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(message.len())
            .min(ERROR_BUFFER_LEN - 1);
        // SAFETY: ErrorText's invariant: this view is the array's only writer
        // and no reference covers it; `length + 1` bytes fit in its 1024.
        unsafe {
            ptr::copy_nonoverlapping(message.as_ptr(), self.text, length);
            self.text.add(length).write(0);
        }
        false
    }
}

/// A foreign string argument, borrowed for one call. Invariant: a nonnull
/// address names `length` readable bytes, or a NUL-terminated string when the
/// view is terminated, for `'a`; for `'a` nothing writes them except the
/// demand's [`ErrorText`] (the C caller may pass back the error array).
#[derive(Clone, Copy)]
pub struct Text<'a> {
    data: *const u8,
    length: usize,
    terminated: bool,
    input: PhantomData<&'a [u8]>,
}

impl<'a> Text<'a> {
    /// # Safety
    /// A nonnull `data` addresses `length` readable bytes for `'a` that nothing
    /// but the demand's [`ErrorText`] writes for `'a`.
    #[inline]
    pub unsafe fn new(data: *const u8, length: u32) -> Self {
        Self {
            data,
            length: length as usize,
            terminated: false,
            input: PhantomData,
        }
    }

    /// # Safety
    /// A nonnull `data` addresses a NUL-terminated string readable for `'a` that
    /// nothing but the demand's [`ErrorText`] writes for `'a`.
    #[inline]
    pub unsafe fn terminated(data: *const u8) -> Self {
        Self {
            data,
            length: 0,
            terminated: true,
            input: PhantomData,
        }
    }

    /// Convenience constructor for a NUL-terminated `*const c_char` argument.
    ///
    /// # Safety
    /// A nonnull `data` addresses a NUL-terminated string readable for `'a` that
    /// nothing but the demand's [`ErrorText`] writes for `'a`.
    #[inline]
    pub unsafe fn from_c_str(data: *const c_char) -> Self {
        // SAFETY: caller upholds `terminated`'s contract; `c_char` and `u8`
        // share size and alignment.
        unsafe { Self::terminated(data.cast()) }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.data.is_null()
    }

    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.data
    }

    /// The stated length (0 for a terminated view).
    #[inline]
    pub fn length(&self) -> u32 {
        self.length as u32
    }

    /// The bytes (up to the NUL of a terminated view). The borrow of the
    /// demand's [`ErrorText`] keeps the array unwritten while they are in use.
    #[inline]
    pub fn bytes<'s>(&'s self, _error: &'s ErrorText<'_>) -> &'s [u8] {
        if !self.terminated && self.length == 0 {
            return &[];
        }
        assert!(!self.data.is_null(), "null foreign text");
        if self.terminated {
            // SAFETY: Text's invariant: a terminated nonnull view is a readable
            // string, unwritten while the ErrorText borrow lasts.
            unsafe { CStr::from_ptr(self.data.cast()) }.to_bytes()
        } else {
            // SAFETY: Text's invariant: `length` readable bytes, unwritten
            // while the ErrorText borrow lasts.
            unsafe { std::slice::from_raw_parts(self.data, self.length) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct OpaqueHandle {
        _opaque: [u8; 0],
    }

    #[derive(Debug, Default)]
    struct DummyModule {
        calls: u32,
        last_seen: Vec<u8>,
    }

    #[test]
    fn handle_layout_matches_repr_c_contract() {
        assert_eq!(std::mem::offset_of!(CAbiHandle<u64>, module), 0);
        assert_eq!(
            std::mem::offset_of!(CAbiHandle<u64>, error),
            std::mem::size_of::<u64>()
        );
        assert_eq!(
            std::mem::size_of::<CAbiHandle<u64>>(),
            std::mem::size_of::<u64>() + ERROR_BUFFER_LEN
        );
    }

    #[test]
    fn error_text_truncates_and_stops_at_nul() {
        let raw = Box::into_raw(Box::new(CAbiHandle::new(DummyModule::default())));
        // SAFETY: `raw` is a live exclusive allocation owned by this test.
        unsafe {
            let mut err = ErrorText::new(ptr::addr_of_mut!((*raw).error));
            assert!(!err.is_set());
            assert_eq!(err.as_ptr(), ptr::addr_of!((*raw).error).cast::<u8>());

            // Embedded NUL stops copy, mirroring snprintf("%s").
            assert!(!err.fail(b"alpha\0beta"));
            assert!(err.is_set());
            assert_eq!(CStr::from_ptr(err.as_ptr().cast()).to_bytes(), b"alpha");

            // Empty message clears the error flag.
            assert!(!err.fail(b""));
            assert!(!err.is_set());
            assert_eq!(CStr::from_ptr(err.as_ptr().cast()).to_bytes(), b"");

            // Messages longer than 1023 bytes truncate cleanly with a trailing NUL.
            let oversized = [b'x'; 2000];
            assert!(!err.fail(&oversized));
            assert!(err.is_set());
            let written = CStr::from_ptr(err.as_ptr().cast()).to_bytes();
            assert_eq!(written.len(), ERROR_BUFFER_LEN - 1);
            assert!(written.iter().all(|&b| b == b'x'));
            assert_eq!(err.as_ptr().add(ERROR_BUFFER_LEN - 1).read(), 0);

            drop(Box::from_raw(raw));
        }
    }

    #[test]
    fn text_sized_and_terminated_views() {
        let raw = Box::into_raw(Box::new(CAbiHandle::new(DummyModule::default())));
        // SAFETY: `raw` is a live allocation owned by this test; all slices are live.
        unsafe {
            let err = ErrorText::new(ptr::addr_of_mut!((*raw).error));

            // Null with zero length yields empty slice without dereferencing.
            let null_empty = Text::new(ptr::null(), 0);
            assert!(null_empty.is_null());
            assert_eq!(null_empty.length(), 0);
            assert!(null_empty.as_ptr().is_null());
            assert_eq!(null_empty.bytes(&err), b"");

            // Sized view preserves interior NUL bytes.
            let payload = b"ab\0cd";
            let sized = Text::new(payload.as_ptr(), payload.len() as u32);
            assert!(!sized.is_null());
            assert_eq!(sized.length(), 5);
            assert_eq!(sized.as_ptr(), payload.as_ptr());
            assert_eq!(sized.bytes(&err), b"ab\0cd");

            // Non-null zero-length sized view yields empty slice.
            let zero = Text::new(payload.as_ptr(), 0);
            assert!(!zero.is_null());
            assert_eq!(zero.bytes(&err), b"");

            // Terminated and from_c_str views stop at first NUL.
            let term = Text::terminated(payload.as_ptr());
            assert!(!term.is_null());
            assert_eq!(term.length(), 0);
            assert_eq!(term.bytes(&err), b"ab");

            let cstr = c"hello world";
            let from_c = Text::from_c_str(cstr.as_ptr());
            assert!(!from_c.is_null());
            assert_eq!(from_c.length(), 0);
            assert_eq!(from_c.bytes(&err), b"hello world");

            drop(Box::from_raw(raw));
        }
    }

    #[test]
    #[should_panic(expected = "null foreign text")]
    fn text_sized_null_nonzero_panics() {
        let raw = Box::into_raw(Box::new(CAbiHandle::new(())));
        let result = std::panic::catch_unwind(|| {
            // SAFETY: `raw` is live; `Text::new(null, 3)` intentionally tests the null assertion.
            unsafe {
                let err = ErrorText::new(ptr::addr_of_mut!((*raw).error));
                let text = Text::new(ptr::null(), 3);
                let _ = text.bytes(&err);
            }
        });
        // SAFETY: reclaim allocation before propagating panic so Miri sees no leak.
        unsafe { drop(Box::from_raw(raw)) };
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }

    #[test]
    #[should_panic(expected = "null foreign text")]
    fn text_terminated_null_panics() {
        let raw = Box::into_raw(Box::new(CAbiHandle::new(())));
        let result = std::panic::catch_unwind(|| {
            // SAFETY: `raw` is live; `Text::from_c_str(null)` intentionally tests the null assertion.
            unsafe {
                let err = ErrorText::new(ptr::addr_of_mut!((*raw).error));
                let text = Text::from_c_str(ptr::null());
                let _ = text.bytes(&err);
            }
        });
        // SAFETY: reclaim allocation before propagating panic so Miri sees no leak.
        unsafe { drop(Box::from_raw(raw)) };
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }

    #[test]
    fn records_handles_null_empty_and_nonempty() {
        // SAFETY: null returns None; `values` is a live aligned array of 3 elements.
        unsafe {
            assert_eq!(records::<u32>(ptr::null(), 0), None);
            assert_eq!(records::<u32>(ptr::null(), 7), None);

            let values = [10u32, 20, 30];
            assert_eq!(records(values.as_ptr(), 0), Some(&[][..]));
            assert_eq!(records(values.as_ptr(), 3), Some(&[10, 20, 30][..]));
        }
    }

    #[test]
    fn invoke_handle_allows_passing_own_error_buffer_as_text() {
        let raw =
            Box::into_raw(Box::new(CAbiHandle::new(DummyModule::default()))).cast::<OpaqueHandle>();
        // SAFETY: `raw` is a live stationary `CAbiHandle<DummyModule>` owned by this test.
        unsafe {
            // Obtain the error pointer BEFORE calling invoke_handle, as a C caller does.
            let err_ptr = CAbiHandle::<DummyModule>::error_ptr(raw, c"null handle");
            assert_eq!(CStr::from_ptr(err_ptr).to_bytes(), b"");

            // Call 1: pass handle's own error buffer back as both sized and terminated Text,
            // read it, mutate module, then write an error through ErrorText, then read via
            // Text again and overwrite once more.
            let r1 = invoke_handle::<OpaqueHandle, DummyModule, i32, &'static str>(
                raw,
                -1,
                |module, error| {
                    module.calls += 1;
                    let sized = Text::new(err_ptr.cast(), 1);
                    let term = Text::from_c_str(err_ptr);
                    assert_eq!(sized.bytes(error), &[0]);
                    assert_eq!(term.bytes(error), b"");
                    module.last_seen.extend_from_slice(term.bytes(error));

                    // Write through ErrorText, then read back via Text pointing to the
                    // same buffer (through both `err_ptr` and `error.as_ptr()`), then overwrite.
                    error.fail(b"first");
                    let from_self = Text::terminated(error.as_ptr());
                    assert_eq!(term.bytes(error), b"first");
                    assert_eq!(from_self.bytes(error), b"first");

                    // Clear error so call 1 succeeds and call 2 can still run.
                    error.fail(b"");
                    assert_eq!(term.bytes(error), b"");
                    Ok(42)
                },
                |error, msg| {
                    error.fail(msg.as_bytes());
                },
            );
            assert_eq!(r1, 42);
            assert_eq!(CStr::from_ptr(err_ptr).to_bytes(), b"");

            // Query succeeds while error is clear and preserves `err_ptr` provenance.
            let calls = CAbiHandle::<DummyModule>::query(raw, 0, |m| m.calls);
            assert_eq!(calls, 1);

            // Call 2: pass `err_ptr` again and return Err so `on_error` populates the buffer.
            let r2 = invoke_handle::<OpaqueHandle, DummyModule, i32, &'static str>(
                raw,
                -1,
                |module, error| {
                    module.calls += 1;
                    let term = Text::from_c_str(err_ptr);
                    assert_eq!(term.bytes(error), b"");
                    Err("recorded failure")
                },
                |error, msg| {
                    error.fail(msg.as_bytes());
                },
            );
            assert_eq!(r2, -1);
            // The original `err_ptr` acquired before Call 1 remains valid to read.
            assert_eq!(CStr::from_ptr(err_ptr).to_bytes(), b"recorded failure");

            // Call 3: sticky error short-circuits before running `action` or `query`.
            let r3 = invoke_handle::<OpaqueHandle, DummyModule, i32, ()>(
                raw,
                -99,
                |_, _| panic!("action must not run after error"),
                |_, _| panic!("on_error must not run after error"),
            );
            assert_eq!(r3, -99);
            assert_eq!(
                CAbiHandle::<DummyModule>::query(raw, 777, |_| {
                    panic!("query must not run after error")
                }),
                777
            );

            drop(Box::from_raw(raw.cast::<CAbiHandle<DummyModule>>()));
        }
    }

    #[test]
    fn null_handle_and_try_new_paths() {
        assert!(CAbiHandle::<DummyModule>::try_new(|| Err("oom")).is_err());
        let ok = CAbiHandle::try_new(|| Ok::<_, &str>(DummyModule::default())).unwrap();
        assert_eq!(ok.module.calls, 0);
        assert_eq!(ok.error[0], 0);

        // SAFETY: null pointers are explicitly handled by every boundary helper.
        unsafe {
            let null_mut: *mut OpaqueHandle = ptr::null_mut();
            let null_const: *const OpaqueHandle = ptr::null();
            let err = CAbiHandle::<DummyModule>::error_ptr(null_const, c"invalid handle");
            assert_eq!(CStr::from_ptr(err), c"invalid handle");
            assert_eq!(
                CAbiHandle::<DummyModule>::query(null_const, 123, |_| unreachable!()),
                123
            );
            assert_eq!(
                invoke_handle::<OpaqueHandle, DummyModule, i32, ()>(
                    null_mut,
                    -7,
                    |_, _| unreachable!(),
                    |_, _| unreachable!(),
                ),
                -7
            );
        }
    }
}
