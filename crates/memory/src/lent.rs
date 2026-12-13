//! An exclusive loan of a value that other raw identities also address.
//!
//! A `&'a mut T` kept in a record asserts uniqueness for the whole of 'a:
//! under the Rust aliasing rules an access through any other pointer to the
//! value ends the reference, even one made while the reference is idle. The
//! source's optimizer context observes a function body (and its statistics)
//! that the pass driver and the owning program also reach through their raw
//! identities between demands. `Lent` keeps the raw identity it was created
//! with and takes a fresh reference from it at each use, so those other
//! accesses stay valid between uses, while safe code sees only borrows whose
//! overlap the borrow checker already excludes: a shared borrow of the loan
//! for a shared reference, an exclusive borrow for an exclusive one.
//!
//! (The unused source-stack loans were removed: `SourceStackLoans`,
//! `SourceTokenOwners`, whose public `names` link carried no lifetime, and
//! `HolderLoan`.)
//!
//! ```compile_fail,E0432
//! use urc_memory::lent::SourceTokenOwners;
//! ```
//!
//! ```compile_fail,E0432
//! use urc_memory::lent::SourceStackLoans;
//! ```
//!
//! ```compile_fail,E0432
//! use urc_memory::lent::HolderLoan;
//! ```
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

pub struct Lent<'a, T: ?Sized> {
    pointer: *mut T,
    _loan: PhantomData<&'a mut T>,
}

impl<'a, T: ?Sized> Lent<'a, T> {
    /// # Safety
    /// pointer addresses an initialized T that stays live, and is neither
    /// moved nor dropped, for 'a. For 'a the T is not accessed through any
    /// identity other than this loan while a reference taken from the loan
    /// is live; between such references other identities may read and write
    /// it. pointer has write provenance for the whole T.
    #[inline(always)]
    pub unsafe fn new(pointer: *mut T) -> Self {
        Self {
            pointer,
            _loan: PhantomData,
        }
    }
    /// Keep the identity and lifetime of an exclusive borrow without
    /// retaining a reference between demands.
    #[inline(always)]
    pub fn from_mut(value: &'a mut T) -> Self {
        Self {
            pointer: std::ptr::from_mut(value),
            _loan: PhantomData,
        }
    }

    /// The lent identity, for raw users that end every borrow of the loan
    /// before they access through it.
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut T {
        self.pointer
    }
}

impl<'a, T: ?Sized> From<&'a mut T> for Lent<'a, T> {
    /// As [`Lent::from_mut`].
    #[inline(always)]
    fn from(value: &'a mut T) -> Self {
        Self::from_mut(value)
    }
}

impl<T: ?Sized> Deref for Lent<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: the loan's contract keeps the T live and initialized for
        // 'a, and excludes every access through another identity while this
        // shared borrow of the loan (and so the result) is live. Exclusive
        // results need an exclusive borrow of the loan, which this excludes.
        unsafe { &*self.pointer }
    }
}

impl<T: ?Sized> DerefMut for Lent<'_, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as deref; the exclusive borrow of the loan excludes every
        // other reference taken from it while the result is live, and the
        // contract excludes accesses through other identities meanwhile.
        unsafe { &mut *self.pointer }
    }
}

#[cfg(test)]
mod tests {
    use super::Lent;

    #[test]
    fn exclusive_borrow_round_trip() {
        let mut owner = [1u32, 2, 3];
        let address = std::ptr::from_mut(&mut owner);
        {
            let mut loan = Lent::from_mut(&mut owner);
            assert_eq!(loan.as_ptr(), address);
            loan[1] = 9;
            assert_eq!(*loan, [1, 9, 3]);
        }
        assert_eq!(owner, [1, 9, 3]);
        let loan: Lent<'_, [u32; 3]> = (&mut owner).into();
        assert_eq!(loan.as_ptr(), address);
    }

    #[test]
    fn raw_accesses_between_borrows() {
        let mut owner = Box::new([1u32, 2, 3]);
        let raw: *mut [u32; 3] = &raw mut *owner;
        {
            // SAFETY: owner outlives the loan and every other access below
            // happens while no borrow of the loan is live.
            let mut loan = unsafe { Lent::new(raw) };
            loan[0] = 10;
            // SAFETY: no borrow of the loan is live across this raw write.
            unsafe { (*raw)[1] = 20 };
            let first = &loan[0];
            assert_eq!(*first, 10);
            assert_eq!(loan[1], 20);
            // SAFETY: the loan's identity, used while none of its borrows lives.
            unsafe { (*loan.as_ptr())[2] = 30 };
            assert_eq!(*loan, [10, 20, 30]);
        }
        assert_eq!(*owner, [10, 20, 30]);
    }
}
