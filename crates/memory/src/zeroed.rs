// SPDX-License-Identifier: Apache-2.0
//! The value C++ gives a trivial record by value-initialization (`T()`,
//! `T{}`) or by `memset(&record, 0, sizeof record)`: every member zero, every
//! pointer null, every flag false.
//!
//! `Zeroed::ZEROED` is that value as a constant, built member by member in
//! safe code, so it needs no `mem::zeroed` and no claim about bit patterns:
//! an implementation that names the wrong value is a wrong value, never an
//! invalid one. A record lists its members once,
//!
//! ```ignore
//! impl Zeroed for Name {
//!     const ZEROED: Self = Self {
//!         global: Zeroed::ZEROED,
//!         components: Zeroed::ZEROED,
//!         location: Zeroed::ZEROED,
//!     };
//! }
//! ```
//!
//! and the compiler rejects the constant when a member is added and not
//! listed. A constant of zeros is stored as the `memset` it replaces. It
//! differs from `mem::zeroed()` in one way only: padding bytes are left
//! unspecified, so a record whose whole representation is hashed or compared
//! bytewise keeps its `memset`.
use std::cell::{Cell, UnsafeCell};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::NonNull;

/// A type with an all-members-zero value.
pub trait Zeroed: Sized {
    /// The value whose every member is zero (null, false, 0.0).
    const ZEROED: Self;
}

/// `T::ZEROED`, for a binding whose type is written or inferred:
/// `let mut name: Name = zeroed();`.
#[inline(always)]
pub const fn zeroed<T: Zeroed>() -> T {
    T::ZEROED
}

macro_rules! zeroed_scalar {
    ($($ty:ty => $zero:expr),* $(,)?) => {$(
        impl Zeroed for $ty {
            const ZEROED: Self = $zero;
        }
    )*};
}

zeroed_scalar!(
    u8 => 0, i8 => 0, u16 => 0, i16 => 0, u32 => 0, i32 => 0, u64 => 0, i64 => 0,
    u128 => 0, i128 => 0, usize => 0, isize => 0, f32 => 0.0, f64 => 0.0,
    bool => false, char => '\0', () => (),
);

impl<T> Zeroed for *const T {
    const ZEROED: Self = std::ptr::null();
}

impl<T> Zeroed for *mut T {
    const ZEROED: Self = std::ptr::null_mut();
}

// None of a reference or of a nonnull pointer is the null pointer (the
// guaranteed null-pointer layout of these Options), so it is the value a
// zeroed C++ pointer member holds.
impl<T> Zeroed for Option<&T> {
    const ZEROED: Self = None;
}

impl<T> Zeroed for Option<&mut T> {
    const ZEROED: Self = None;
}

impl<T> Zeroed for Option<NonNull<T>> {
    const ZEROED: Self = None;
}

impl<T: Zeroed, const N: usize> Zeroed for [T; N] {
    const ZEROED: Self = [T::ZEROED; N];
}

impl<T: Zeroed> Zeroed for Cell<T> {
    const ZEROED: Self = Cell::new(T::ZEROED);
}

impl<T: Zeroed> Zeroed for UnsafeCell<T> {
    const ZEROED: Self = UnsafeCell::new(T::ZEROED);
}

// A member C++ leaves indeterminate: zero bytes, as the memset leaves them,
// for any T (MaybeUninit has no invalid contents).
impl<T> Zeroed for MaybeUninit<T> {
    const ZEROED: Self = MaybeUninit::zeroed();
}

impl<T: ?Sized> Zeroed for PhantomData<T> {
    const ZEROED: Self = PhantomData;
}

impl<T, K> Zeroed for super::arena_link::Link<T, K> {
    const ZEROED: Self = Self::null();
}

impl<T> Zeroed for super::arena_link::SameArenaLink<T> {
    const ZEROED: Self = Self::null();
}

impl<T> Zeroed for super::arena_link::IdentityLink<T> {
    const ZEROED: Self = Self::null();
}

impl<T> Zeroed for super::arena_link::ValueLink<T> {
    const ZEROED: Self = Self::null();
}

impl Zeroed for super::arena_link::CStrLink {
    const ZEROED: Self = Self::null();
}

impl Zeroed for super::arena_link::LengthPrefixedU64Link {
    const ZEROED: Self = Self::null();
}

impl<T, Aux: Zeroed, Extra, Extra2> Zeroed
    for super::arena_slice::PackedRefSlice<T, Aux, Extra, Extra2>
{
    const ZEROED: Self = Self::empty(Aux::ZEROED);
}

impl<A, B> Zeroed for super::arena_slice::CountedByteLink<A, B> {
    const ZEROED: Self = Self::null();
}

impl<E> Zeroed for super::arena_slice::LocatedChildList<E> {
    const ZEROED: Self = Self::none();
}

impl<P, Aux: Zeroed, A, B, C> Zeroed for super::arena_slice::ParallelLinkGroup3<P, Aux, A, B, C> {
    const ZEROED: Self = Self::empty(Aux::ZEROED);
}

impl<T, Aux: Zeroed> Zeroed for super::arena_slice::PackedCellSlice<T, Aux> {
    const ZEROED: Self = Self::empty(Aux::ZEROED);
}

impl<H0: Zeroed, H1: Zeroed, Tail: Zeroed, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0> Zeroed
    for super::arena_link::TaggedWordCell<H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
{
    const ZEROED: Self = Self::empty(H0::ZEROED, H1::ZEROED, Tail::ZEROED);
}
