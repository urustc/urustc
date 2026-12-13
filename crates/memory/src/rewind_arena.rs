//! Lifetime lifting for committed tentative parses: the sealed [`Liftable`]
//! family of handle shapes whose arena lifetime may be extended from an inner
//! speculation scope to its enclosing one once the inner allocations are kept,
//! and the [`Outlives`] witness that hands a closure an implied `'a: 'b`.
//!
//! The speculation primitive that calls `lift_unchecked` lives with its
//! user; this module holds only the shapes and the witness. (The Train 120
//! rewind arena, its rollback containers and their scratch frames were
//! removed: nothing used them, and their containers carried no lifetime, so
//! a container kept from one speculation passed the (session, depth) check
//! of a later one at the same depth and read its freed block.)
//!
//! ```compile_fail,E0432
//! use urc_memory::rewind_arena::{RewindArenaStorage, RewindOptRef, RewindVec};
//! use urc_memory::scratch_list_h::{RewindRefScratchStack, RewindScratchStack};
//! ```

use super::arena_slice::ArenaSlice;
use super::node::{DraftNode, Node, RefNode};
use std::marker::PhantomData;
use std::ptr;

/// Zero-sized proof witness that lifetime `'a` outlives `'b` (`'a: 'b`).
///
/// Passed into higher-rank closures (a speculation body) so the closure
/// body receives `'a: 'b` as an implied bound without restricting `'b` to
/// `'static`.
#[derive(Clone, Copy)]
pub struct Outlives<'a: 'b, 'b>(PhantomData<(&'a (), &'b ())>);

impl<'a: 'b, 'b> Outlives<'a, 'b> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self(PhantomData)
    }

    #[inline(always)]
    pub const fn reborrow_ref<T: ?Sized>(self, r: &'a T) -> &'b T {
        r
    }

    #[inline(always)]
    pub const fn reborrow_slice<T>(self, s: &'a [T]) -> &'b [T] {
        s
    }

    #[inline(always)]
    pub const fn reborrow_node<T>(self, node: Node<'a, T>) -> Node<'b, T> {
        node
    }

    #[inline(always)]
    pub const fn reborrow_ref_node<T>(self, node: RefNode<'a, T>) -> RefNode<'b, T> {
        node
    }
}

impl<'a: 'b, 'b> Default for Outlives<'a, 'b> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

mod rewind_sealed {
    pub trait LiftSealed {}
}

/// Sealed family of types whose arena lifetime `'a` can be safely lifted from
/// an inner committed speculation `'inner` to its enclosing scope `'outer`.
///
/// `At` has no `where Self: 'a` (review S-10): a region form quantifies its
/// closure over the region's brand (`for<'i>`), and such a bound would make a
/// marker that holds the host's lifetime (`LiftRebrand<SpecifierInfos<'a>>`,
/// `LiftVal<NameInfo<'a>>`) outlive every brand, `'static` included. The
/// markers whose `At` borrows their parameter (nodes, slices, references)
/// take a `'static` one instead: the syntax records are. (The trivial
/// bounds `'from: 'from` and `'to: 'to` on `lift_unchecked` keep both
/// lifetimes early-bound in every impl, as `Self: 'from + 'to` did.)
pub trait Liftable: rewind_sealed::LiftSealed {
    type At<'a>;

    /// # Safety
    /// Every `'from` reference or arena handle inside `value` belongs to an
    /// arena whose slabs have been committed into (or already outlive) `'to`.
    unsafe fn lift_unchecked<'from, 'to>(value: Self::At<'from>) -> Self::At<'to>
    where
        'from: 'from,
        'to: 'to;
}

macro_rules! impl_liftable_primitive {
    ($($ty:ty),* $(,)?) => {
        $(
            impl rewind_sealed::LiftSealed for $ty {}
            impl Liftable for $ty {
                type At<'a> = $ty;
                #[inline(always)]
                unsafe fn lift_unchecked<'from, 'to>(value: Self::At<'from>) -> Self::At<'to>
                where
                    'from: 'from,
                    'to: 'to,
                {
                    value
                }
            }
        )*
    };
}

impl_liftable_primitive!((), bool, u8, u16, u32, u64, usize, i32, i64);

/// Marker lifting any value `T` independent of the speculation lifetime.
pub struct LiftVal<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftVal<T> {}
impl<T> Liftable for LiftVal<T> {
    type At<'a> = T;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: T) -> T
    where
        'from: 'from,
        'to: 'to,
    {
        value
    }
}

/// A value type of the user crate whose only dependence on the brand is
/// through leaf handles of that brand (a parser's info records with their
/// node links, step K item C): [`LiftRebrand`] lifts it as each handle in
/// it would be lifted.
///
/// # Safety
/// For all brands `'s` and `'t`, `At<'s>` and `At<'t>` are the same type up
/// to the brand (same layout and validity), and a value of `At<'s>` holds
/// nothing of brand `'s` but nodes, records and arrays allocated at `'s` or
/// before (the referents [`LiftNode`], [`LiftRefNode`] and
/// [`LiftArenaSlice`] lift), as raw pointers or as those handles: when the
/// region of `'s` is kept into `'t`, every such referent stays allocated
/// for `'t`. It has no drop glue.
pub unsafe trait Rebrand {
    type At<'s>;
}

/// Marker lifting a [`Rebrand`] type's `At<'inner>` -> `At<'outer>`.
pub struct LiftRebrand<T>(PhantomData<fn() -> T>);
impl<T: Rebrand> rewind_sealed::LiftSealed for LiftRebrand<T> {}
impl<T: Rebrand> Liftable for LiftRebrand<T> {
    type At<'a> = T::At<'a>;

    /// # Safety
    /// Liftable::lift_unchecked's contract: the region of `'from` is kept
    /// into `'to`, so every referent the value reaches (Rebrand's contract:
    /// nodes, records and arrays allocated at `'from` or before) stays
    /// allocated for `'to`.
    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: T::At<'from>) -> T::At<'to>
    where
        'from: 'from,
        'to: 'to,
    {
        let value = std::mem::ManuallyDrop::new(value);
        // SAFETY: the two types differ only in the brand (Rebrand's
        // contract), so the bits are a valid `At<'to>`; what they reach is
        // allocated for 'to (this function's contract: the region of 'from
        // is kept into 'to). The original is not dropped (no drop glue).
        unsafe { std::mem::transmute_copy::<T::At<'from>, T::At<'to>>(&value) }
    }
}

/// Marker lifting `Node<'inner, T>` -> `Node<'outer, T>`.
pub struct LiftNode<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftNode<T> {}
impl<T: 'static> Liftable for LiftNode<T> {
    type At<'a> = Node<'a, T>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: Node<'from, T>) -> Node<'to, T>
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees `value`'s arena committed into `'to`.
        unsafe { Node::from_ptr(value.as_ptr()) }
    }
}

/// Marker lifting `RefNode<'inner, T>` -> `RefNode<'outer, T>`.
pub struct LiftRefNode<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftRefNode<T> {}
impl<T: 'static> Liftable for LiftRefNode<T> {
    type At<'a> = RefNode<'a, T>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: RefNode<'from, T>) -> RefNode<'to, T>
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees `value`'s arena committed into `'to`.
        unsafe { RefNode::from_ptr(value.as_ptr()) }
    }
}

/// Marker lifting `LateFill<'inner, T>` -> `LateFill<'outer, T>`: the
/// holder was published in the region that is kept, so its storage now
/// lives as long as the enclosing brand, and a target of that brand
/// outlives it. (No `Carry`: a token of an enclosing brand is never given to
/// a region at the region's brand.)
pub struct LiftLateFill<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftLateFill<T> {}
impl<T: 'static> Liftable for LiftLateFill<T> {
    type At<'a> = super::node::LateFill<'a, T>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(
        value: super::node::LateFill<'from, T>,
    ) -> super::node::LateFill<'to, T>
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees the holder's arena committed into `'to`.
        unsafe { value.lift() }
    }
}

/// Marker lifting `LateRecord<'inner, R>` -> `LateRecord<'outer, R>`, as
/// [`LiftLateFill`]: the holder was published in the region that is kept.
/// (No `Carry`.)
pub struct LiftLateRecord<R>(PhantomData<fn() -> R>);
impl<R> rewind_sealed::LiftSealed for LiftLateRecord<R> {}
impl<R: 'static> Liftable for LiftLateRecord<R> {
    type At<'a> = super::node::LateRecord<'a, R>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(
        value: super::node::LateRecord<'from, R>,
    ) -> super::node::LateRecord<'to, R>
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees the holder's arena committed into `'to`.
        unsafe { value.lift() }
    }
}

/// Marker lifting `Vec<L::At<'inner>>` -> `Vec<L::At<'outer>>`, element by
/// element as `L` lifts each (the late tokens of a C identifier-list clause's
/// parameters, `LiftVec<LiftLateRecord<_>>`). The vector itself is heap
/// storage, not the arena's: only its elements depend on the brand.
pub struct LiftVec<L>(PhantomData<fn() -> L>);
impl<L: Liftable> rewind_sealed::LiftSealed for LiftVec<L> {}
impl<L: Liftable> Liftable for LiftVec<L> {
    type At<'a> = Vec<L::At<'a>>;

    /// # Safety
    /// Liftable::lift_unchecked's contract, which covers each element: the
    /// region of `'from` is kept into `'to`; the vector's own heap storage
    /// does not depend on the brand.
    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: Vec<L::At<'from>>) -> Vec<L::At<'to>>
    where
        'from: 'from,
        'to: 'to,
    {
        value
            .into_iter()
            // SAFETY: delegates to `L::lift_unchecked` for each element,
            // under this call's contract.
            .map(|element| unsafe { L::lift_unchecked(element) })
            .collect()
    }
}

/// Marker lifting `DraftNode<'inner, T>` -> `DraftNode<'outer, T>`.
pub struct LiftDraftNode<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftDraftNode<T> {}
impl<T: 'static> Liftable for LiftDraftNode<T> {
    type At<'a> = DraftNode<'a, T>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: DraftNode<'from, T>) -> DraftNode<'to, T>
    where
        'from: 'from,
        'to: 'to,
    {
        let ptr = value.raw_ptr();
        // SAFETY: caller guarantees `value`'s arena committed into `'to`.
        unsafe { DraftNode::from_ptr(ptr) }
    }
}

/// Marker lifting `ArenaSlice<'inner, T>` -> `ArenaSlice<'outer, T>`.
pub struct LiftArenaSlice<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftArenaSlice<T> {}
impl<T: 'static> Liftable for LiftArenaSlice<T> {
    type At<'a> = ArenaSlice<'a, T>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: ArenaSlice<'from, T>) -> ArenaSlice<'to, T>
    where
        'from: 'from,
        'to: 'to,
    {
        let raw = value.as_raw_slice();
        // SAFETY: caller guarantees `value`'s backing slab committed into `'to`.
        unsafe { ArenaSlice::from_raw_parts(raw.as_ptr(), raw.len()) }
    }
}

/// Marker lifting `&'inner [T]` -> `&'outer [T]`.
pub struct LiftSliceRef<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftSliceRef<T> {}
impl<T: 'static> Liftable for LiftSliceRef<T> {
    type At<'a> = &'a [T];

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: &'from [T]) -> &'to [T]
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees `value`'s backing slab committed into `'to`.
        unsafe { std::slice::from_raw_parts(value.as_ptr(), value.len()) }
    }
}

/// Marker lifting `&'inner T` -> `&'outer T`.
pub struct LiftRef<T>(PhantomData<fn() -> T>);
impl<T> rewind_sealed::LiftSealed for LiftRef<T> {}
impl<T: 'static> Liftable for LiftRef<T> {
    type At<'a> = &'a T;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: &'from T) -> &'to T
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: caller guarantees `value`'s backing slab committed into `'to`.
        unsafe { &*ptr::from_ref(value) }
    }
}

impl<L: Liftable> rewind_sealed::LiftSealed for Option<L> {}
impl<L: Liftable> Liftable for Option<L> {
    type At<'a> = Option<L::At<'a>>;

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(value: Option<L::At<'from>>) -> Option<L::At<'to>>
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: delegates directly to `L::lift_unchecked`.
        value.map(|v| unsafe { L::lift_unchecked(v) })
    }
}

impl<A: Liftable, B: Liftable> rewind_sealed::LiftSealed for (A, B) {}
impl<A: Liftable, B: Liftable> Liftable for (A, B) {
    type At<'a> = (A::At<'a>, B::At<'a>);

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(
        (a, b): (A::At<'from>, B::At<'from>),
    ) -> (A::At<'to>, B::At<'to>)
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: delegates directly to each component's `lift_unchecked`.
        unsafe { (A::lift_unchecked(a), B::lift_unchecked(b)) }
    }
}

impl<A: Liftable, B: Liftable, C: Liftable> rewind_sealed::LiftSealed for (A, B, C) {}
impl<A: Liftable, B: Liftable, C: Liftable> Liftable for (A, B, C) {
    type At<'a> = (A::At<'a>, B::At<'a>, C::At<'a>);

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(
        (a, b, c): (A::At<'from>, B::At<'from>, C::At<'from>),
    ) -> (A::At<'to>, B::At<'to>, C::At<'to>)
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: delegates directly to each component's `lift_unchecked`.
        unsafe {
            (
                A::lift_unchecked(a),
                B::lift_unchecked(b),
                C::lift_unchecked(c),
            )
        }
    }
}

impl<A: Liftable, B: Liftable, C: Liftable, D: Liftable> rewind_sealed::LiftSealed
    for (A, B, C, D)
{
}
impl<A: Liftable, B: Liftable, C: Liftable, D: Liftable> Liftable for (A, B, C, D) {
    type At<'a> = (A::At<'a>, B::At<'a>, C::At<'a>, D::At<'a>);

    #[inline(always)]
    unsafe fn lift_unchecked<'from, 'to>(
        (a, b, c, d): (A::At<'from>, B::At<'from>, C::At<'from>, D::At<'from>),
    ) -> (A::At<'to>, B::At<'to>, C::At<'to>, D::At<'to>)
    where
        'from: 'from,
        'to: 'to,
    {
        // SAFETY: delegates directly to each component's `lift_unchecked`.
        unsafe {
            (
                A::lift_unchecked(a),
                B::lift_unchecked(b),
                C::lift_unchecked(c),
                D::lift_unchecked(d),
            )
        }
    }
}
