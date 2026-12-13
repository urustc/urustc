//! A RefCell without its borrow-flag word, for members that are plain C++
//! objects (a std::vector inside a heap record): the flag makes the Rust
//! record one word larger than the C++ one, and so changes the size of every
//! heap request for it. The single-threaded exclusivity RefCell checked at run
//! time is instead a stated contract at each of the few access sites.
use std::cell::UnsafeCell;

pub struct FlaglessCell<T>(UnsafeCell<T>);

impl<T> FlaglessCell<T> {
    pub const fn new(value: T) -> Self {
        Self(UnsafeCell::new(value))
    }
    /// # Safety
    /// No reference obtained from exclusive may be live while the result is.
    #[inline(always)]
    pub unsafe fn shared(&self) -> &T {
        // SAFETY: the caller excludes every exclusive reference.
        unsafe { &*self.0.get() }
    }
    /// # Safety
    /// No other reference into the value may be live while the result is.
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn exclusive(&self) -> &mut T {
        // SAFETY: the caller excludes every other reference.
        unsafe { &mut *self.0.get() }
    }
}
