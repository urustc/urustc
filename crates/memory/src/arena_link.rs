//! A C++ pointer member between records of a long-lived arena (the semantic
//! graph's scopes, bindings and lists). The member keeps the pointer's size
//! and layout (`Cell<*mut T>`), so a zeroed record holds a null link, as the
//! C++ memset leaves it.
//!
//! The records have no lifetime parameter, as `Identifier` has none: each one
//! is allocated in an arena, initialized there, then reached only by shared
//! references and raw identities, and never moved, copied or destroyed while
//! it is in use. `set` is the one way to store a target, and its contract is
//! the invariant of the type: a stored target is a T that stays live, at its
//! address and with its state changed only through its own Cells, while the
//! link holds it and while any reference lent from it then is in use. So `get`
//! can lend the target for as long as the borrow of the link.
use std::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A required, read-only link owned by a record that cannot escape its
/// target's owner. Neither copying the link nor replacing its target is a
/// safe operation. Reading does not test a pointer the source never tests.
#[repr(transparent)]
pub struct RequiredLink<T>(NonNull<T>);

impl<T> RequiredLink<T> {
    /// # Safety
    /// The target is a live, initialized, shareable T at a stable address.
    /// It stays live and shareable while this link or any of its borrows is
    /// in use. The pointer has provenance for the whole T.
    #[inline(always)]
    pub unsafe fn new(target: *const T) -> Self {
        debug_assert!(!target.is_null());
        // SAFETY: new requires a nonnull target with that provenance.
        Self(unsafe { NonNull::new_unchecked(target.cast_mut()) })
    }

    #[inline(always)]
    pub fn get(&self) -> &T {
        // SAFETY: new's contract covers every borrow of the link, and the
        // link offers no exclusive access or way to change its target.
        unsafe { self.0.as_ref() }
    }

    #[inline(always)]
    pub const fn ptr(&self) -> *const T {
        self.0.as_ptr()
    }
}

/// A non-null interior-mutable arena link (`Cell<NonNull<T>>`, 8 bytes).
///
/// Like [`RequiredLink<T>`], reading requires zero null test; like [`Link<T>`],
/// a monotonic arena record can redirect it once after publication (e.g.
/// `Type::canonical` / `Type::unqualified`) via [`crate::arena_h::ArenaNode::set_required_link_ref`].
#[repr(transparent)]
pub struct RequiredCellLink<T>(Cell<NonNull<T>>);

impl<T> RequiredCellLink<T> {
    /// # Safety
    /// Same contract as [`RequiredLink::new`].
    #[inline(always)]
    pub unsafe fn new(target: *const T) -> Self {
        debug_assert!(!target.is_null());
        // SAFETY: caller guarantees non-null live shareable `T`.
        Self(Cell::new(unsafe {
            NonNull::new_unchecked(target.cast_mut())
        }))
    }

    #[inline(always)]
    pub fn get(&self) -> &T {
        // SAFETY: every stored target is non-null, live, and shareable for at
        // least the holder's lifetime.
        unsafe { self.0.get().as_ref() }
    }

    #[inline(always)]
    pub fn ptr(&self) -> *const T {
        self.0.get().as_ptr()
    }

    /// # Safety
    /// `target` is non-null and meets `Link::set`'s contract for this holder.
    #[inline(always)]
    pub unsafe fn set(&self, target: *const T) {
        debug_assert!(!target.is_null());
        // SAFETY: caller guarantees non-null target.
        self.0
            .set(unsafe { NonNull::new_unchecked(target.cast_mut()) });
    }
}

/// A nullable arena link (`Cell<*mut T>`, 8 bytes) restricted to targets whose
/// nodes carry the **exact same** monotonic brand `'id` as its holder. A brand
/// promises only that every record a value of the brand reaches lives at
/// least until the brand ends; it does not name an arena, and the target may
/// lie in another arena of the same brand. That is all the reader needs.
///
/// Because [`crate::arena_h::ArenaNode::set_same_link`] enforces identical `'id`,
/// [`crate::arena_h::ArenaNode::get_same_link`] can safely recover
/// `Option<ArenaNode<'id, T>>` without adding a lifetime parameter to the
/// enclosing record struct.
#[repr(transparent)]
pub struct SameArenaLink<T>(Cell<*mut T>);

impl<T> SameArenaLink<T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(std::ptr::null_mut()))
    }

    #[inline(always)]
    pub fn get(&self) -> Option<&T> {
        // SAFETY: every non-null target was stored with the holder's brand,
        // so it lives as long as the holder is reachable and is never moved
        // or mutably borrowed after publication.
        unsafe { self.0.get().as_ref() }
    }

    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(std::ptr::null_mut());
    }

    #[inline(always)]
    pub fn handle(&self) -> Option<super::derived::GraphRef<'_, T>>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        // SAFETY: a stored target is a whole record that lives until the
        // holder's brand ends (set's contract), so through this borrow too.
        unsafe { super::derived::GraphRef::from_nullable(self.0.get()) }
    }

    #[inline(always)]
    pub fn get_as<D: super::derived::Derived<Base = T>>(&self) -> Option<&D>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        let target = self.0.get();
        // SAFETY: same as `Link::get_as`.
        let base = unsafe { target.as_ref() }?;
        if D::matches(base) {
            // SAFETY: `Derived::matches` certified a live `D` with whole-record provenance.
            Some(unsafe { &*target.cast::<D>() })
        } else {
            None
        }
    }

    /// # Safety
    /// `target` is null or a whole record, with full allocation provenance,
    /// that stays live and in place, and is not mutably borrowed, until every
    /// brand under which the holder can be reached has ended: a reader of
    /// brand `'id` gets the target back as a node of brand `'id`. A node of
    /// the holder's brand (in the same arena or in another arena of that
    /// brand) satisfies this.
    #[inline(always)]
    pub unsafe fn set(&self, target: *mut T) {
        self.0.set(target);
    }
}

/// How far a link to `T` may be read: the two kinds a [`LinkTarget`] picks.
pub mod reach {
    mod sealed {
        pub trait Sealed {}
    }
    /// The kind a [`super::LinkTarget::Reach`] names (sealed: exactly
    /// [`Whole`] or [`Narrow`]).
    pub trait Reach: sealed::Sealed {}
    /// Links to the type lend whole-record handles ([`super::Link::get_as`],
    /// [`super::Link::handle`], [`super::Link::node`] and their draft and
    /// same-arena forms), which read past `T` into a derived record or an
    /// extension. Safe writers therefore take handles only (`ArenaNode`,
    /// `GraphRef`, `Node`), whose pointers carry the whole allocation.
    pub enum Whole {}
    /// Links to the type lend `&T` only (`get`, `ptr`, `ref_node`), so safe
    /// writers may store any shared `&T`, a field of a larger record included.
    pub enum Narrow {}
    impl sealed::Sealed for Whole {}
    impl sealed::Sealed for Narrow {}
    impl Reach for Whole {}
    impl Reach for Narrow {}

    /// The default link kind: the target type's [`super::LinkTarget::Reach`]
    /// decides. The other kind is [`Narrow`] itself, a link that lends `&T`
    /// only whatever `T`'s reach ([`super::RefLink`], [`super::RefValueLink`]).
    pub enum ByTarget {}
    impl sealed::Sealed for ByTarget {}

    /// Link kinds whose safe writers may store a plain `&U`.
    pub trait NarrowSlot<U>: sealed::Sealed {}
    impl<U: super::LinkTarget<Reach = Narrow>> NarrowSlot<U> for ByTarget {}
    impl<U> NarrowSlot<U> for Narrow {}
}

/// The one [`reach`] kind of every link to `Self`.
///
/// A plain reference `&T` carries provenance for `size_of::<T>()` bytes, so a
/// link written from a field reference (`&record.base`) must never be read as
/// the record around it. Coherence gives each type exactly one `Reach`: the
/// reference-taking setters (`set_link_ref`, `set_link_ref_node`,
/// `set_link_derived`, `set_value_link_ref`, `set_ast_link`,
/// `set_ast_ref_link`, `ArenaCellSlice::set_ref`/`set_ref_node`) require
/// [`reach::Narrow`], and every reader that lends a handle requires
/// [`reach::Whole`]. Implementing it is safe either way: neither choice gives
/// both capabilities.
///
/// ```compile_fail,E0271
/// use urc_memory::arena_link::{Link, LinkTarget, reach};
/// struct Base(u8);
/// impl LinkTarget for Base { type Reach = reach::Narrow; }
/// fn widen(link: &Link<Base>) {
///     let _ = link.handle(); // a narrow link lends no handle
/// }
/// ```
///
/// ```compile_fail,E0271
/// use urc_memory::arena_link::{Link, LinkTarget, reach};
/// use urc_memory::node::DraftVal;
/// struct Base(u8);
/// impl LinkTarget for Base { type Reach = reach::Whole; }
/// fn narrow<'a>(draft: &mut DraftVal<'a, Link<Base>>, field: &'a Base) {
///     draft.set_link_ref(|l| l, Some(field)); // a whole link takes no `&T`
/// }
/// ```
///
/// A [`RefLink`] lends no handle, and its pointer cannot be copied into a
/// whole-kind link:
///
/// ```compile_fail,E0599
/// use urc_memory::arena_link::{LinkTarget, RefLink, reach};
/// struct Base(u8);
/// impl LinkTarget for Base { type Reach = reach::Whole; }
/// fn widen(link: &RefLink<Base>) {
///     let _ = link.handle();
/// }
/// ```
///
/// ```compile_fail,E0308
/// use urc_memory::arena_h::ArenaNode;
/// use urc_memory::arena_link::{Link, LinkTarget, RefLink, reach};
/// struct Base(u8);
/// impl LinkTarget for Base { type Reach = reach::Whole; }
/// struct Pair { narrow: RefLink<Base>, whole: Link<Base> }
/// fn launder(pair: ArenaNode<'_, Pair>) {
///     pair.copy_link_from(|p| &p.whole, pair.as_ref(), |p| &p.narrow);
/// }
/// ```
pub trait LinkTarget {
    type Reach: reach::Reach;
}

/// A link that lends `&T` only, whatever `T`'s [`LinkTarget::Reach`]: for a
/// member written from plain references to a type whose other links lend
/// handles.
pub type RefLink<T> = Link<T, reach::Narrow>;

/// The [`ValueLink`] form of [`RefLink`].
pub type RefValueLink<T> = ValueLink<T, reach::Narrow>;

// Scalars head no derived or extended record, so links to them lend `&T` only.
macro_rules! narrow_scalars {
    ($($t:ty),* $(,)?) => { $(impl LinkTarget for $t { type Reach = reach::Narrow; })* };
}
narrow_scalars!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, bool, char, f32, f64
);
// An array of such scalars (a floating literal's value bits) heads none
// either: a reference to it covers the whole array, which is all a link
// to it lends.
impl<T: LinkTarget<Reach = reach::Narrow>, const N: usize> LinkTarget for [T; N] {
    type Reach = reach::Narrow;
}

/// `K` is the link's kind: [`reach::ByTarget`] (the default) or
/// [`reach::Narrow`] ([`RefLink`]).
///
/// Invariant in `T` (the `Cell`) and in `K` (the zero-sized `fn(K) -> K`
/// marker): a link member is written through a shared projection (the
/// setters, and a [`DraftCopy`](crate::node::DraftCopy) copy's
/// [`LinkCopy::link`](crate::node::LinkCopy::link)), which must name the
/// member at exactly its declared type (pinned in [`CopyLink`](crate::node::CopyLink)'s
/// variance table).
#[repr(transparent)]
pub struct Link<T, K = reach::ByTarget>(Cell<*mut T>, PhantomData<fn(K) -> K>);

impl<T, K> Link<T, K> {
    /// A null link.
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(std::ptr::null_mut()), PhantomData)
    }

    /// A link holding target, as a C++ member initializer stores it.
    ///
    /// # Safety
    /// set's contract for target, for the record this link is placed in.
    #[inline(always)]
    pub const unsafe fn new(target: *const T) -> Self {
        Self(Cell::new(target.cast_mut()), PhantomData)
    }

    /// The target, or None for a null link.
    #[inline(always)]
    pub fn get(&self) -> Option<&T> {
        // SAFETY: set's contract: a nonnull target is live, unmoved and
        // shareable for as long as the holder, which outlives this borrow.
        unsafe { self.0.get().as_ref() }
    }

    /// The target's identity (null for a null link), as the C++ pointer.
    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get()
    }

    /// The member's own address, as C++ `&record->link` (writing through it
    /// is set, with set's contract).
    #[inline(always)]
    pub fn as_ptr(&self) -> *mut *mut T {
        self.0.as_ptr()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    /// Clears the link to null. Clearing cannot introduce a dangling target.
    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(std::ptr::null_mut());
    }

    /// Stores target (null clears the link).
    ///
    /// # Safety
    /// target is null or addresses a T that stays live and unmoved, with its
    /// state changed only through Cells (never through a mutable reference),
    /// while this link holds it and while any reference get lent from it then
    /// is in use. When `T: LinkTarget<Reach = Whole>` (or `T` has no
    /// `LinkTarget` impl), target carries the provenance of the whole
    /// allocation it heads (a base embedded first in a Derived record or an
    /// extended record is that record's address, with its provenance).
    /// A target that is a syntax node is a linked node (compat::node), for
    /// as long as safe code can read the record this link is placed in.
    #[inline(always)]
    pub unsafe fn set(&self, target: *const T) {
        self.0.set(target.cast_mut());
    }
}

impl<T> Link<T> {
    /// The target as the derived record D, when its base says it is one
    /// (the C++ kind test and static_cast); None for a null link or another
    /// kind.
    #[inline(always)]
    pub fn get_as<D: super::derived::Derived<Base = T>>(&self) -> Option<&D>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        let target = self.0.get();
        // SAFETY: set's contract: a nonnull target is a T that is live,
        // unmoved and shareable for as long as the holder, which outlives
        // this borrow.
        let base = unsafe { target.as_ref() }?;
        if D::matches(base) {
            // SAFETY: Derived's contract: a matching base is the first member
            // of a live D, and set's contract stored the D's own address, so
            // the D is live and shareable for this borrow, as the base is.
            Some(unsafe { &*target.cast::<D>() })
        } else {
            None
        }
    }
}

/// A nullable graph link whose existing clients read its pointer identity.
/// Typed clients can borrow without repeating the holder's proof.
#[repr(transparent)]
pub struct IdentityLink<T>(Link<T>);

impl<T> IdentityLink<T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Link::null())
    }

    #[inline(always)]
    pub fn get(&self) -> *const T {
        self.0.ptr()
    }

    #[inline(always)]
    pub fn ptr(&self) -> *const T {
        self.0.ptr()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    #[inline(always)]
    pub fn borrow(&self) -> Option<&T> {
        self.0.get()
    }

    /// # Safety
    /// target is null or meets Link::set's contract for this holder.
    #[inline(always)]
    pub unsafe fn set(&self, target: *const T) {
        // SAFETY: set requires a live shareable record through every loan.
        unsafe { self.0.set(target) };
    }
}

/// Nullable NUL-terminated C-string link (`Cell<*const c_char>`, 8 bytes) stored
/// inside a stationary arena record.
///
/// Neither `Copy` nor `Clone`; safe writes accept `'static CStr` directly or a
/// `BorrowedCStr<'t>` with `'t: 'id` through [`crate::arena_h::ArenaNode::set_cstr_link`].
#[repr(transparent)]
pub struct CStrLink(Cell<*const std::ffi::c_char>);

impl CStrLink {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn get(&self) -> *const std::ffi::c_char {
        self.0.get()
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(std::ptr::null());
    }

    #[inline(always)]
    pub fn set_static(&self, text: &'static std::ffi::CStr) {
        self.0.set(text.as_ptr());
    }

    #[inline(always)]
    pub fn as_cstr(&self) -> Option<&std::ffi::CStr> {
        let p = self.0.get();
        if p.is_null() {
            None
        } else {
            // SAFETY: every non-null pointer stored via `set_static`, `set`, or
            // `ArenaNode::set_cstr_link` addresses a live NUL-terminated C string
            // valid for at least the borrow of this holder.
            Some(unsafe { std::ffi::CStr::from_ptr(p) })
        }
    }

    #[inline(always)]
    pub fn as_bytes(&self) -> Option<&[u8]> {
        self.as_cstr().map(std::ffi::CStr::to_bytes)
    }

    /// # Safety
    /// `target` is null or addresses a NUL-terminated C string that stays live
    /// and immutable for as long as this link or any reference lent from it is
    /// in use.
    #[inline(always)]
    pub unsafe fn set(&self, target: *const std::ffi::c_char) {
        self.0.set(target);
    }
}

impl<T> Link<T> {
    /// The target as a node handle, or None for a null link: for a link
    /// between syntax nodes that the analysis sets after parsing. Unlike
    /// get, the handle keeps the stored pointer, so it can be downcast.
    #[inline(always)]
    pub fn node(&self) -> Option<super::node::Node<'_, T>>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        // SAFETY: set's contract for a syntax node: null or a linked node,
        // stored with its record's provenance, for as long as the holder can
        // be read, which covers this borrow of the holder.
        unsafe { super::node::Node::from_nullable(self.0.get()) }
    }
}

impl<T, K> Link<T, K> {
    /// The target as a non-polymorphic AST [`RefNode`], or `None` for a null link.
    #[inline(always)]
    pub fn ref_node(&self) -> Option<super::node::RefNode<'_, T>> {
        self.get().map(super::node::RefNode::from_ref)
    }
}

/// 8-byte nullable arena link (`Cell<*const u64>`) to a length-prefixed word
/// array `[len as u64, w0, ..., w_{len-1}]` (exact C++ `TemplateParameterEntity::key`
/// layout: 8 bytes, align 8).
///
/// Neither `Copy` nor `Clone`: non-null targets can only be installed through
/// [`crate::arena_h::ArenaNode::set_u64_prefixed`],
/// [`crate::arena_h::InArena::set_u64_prefixed`],
/// [`crate::node::DraftVal::set_u64_prefixed`], or `unsafe` [`Self::set_raw`],
/// tying every borrowed word slice to the stationary holder's lifetime.
#[repr(transparent)]
pub struct LengthPrefixedU64Link(Cell<*const u64>);

impl LengthPrefixedU64Link {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(std::ptr::null()))
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_null()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.0.set(std::ptr::null());
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const u64 {
        self.0.get()
    }

    /// Borrow the payload words `&[w0..w_{len-1}]` (skipping the leading count
    /// word), or `None` when null.
    #[inline(always)]
    pub fn get(&self) -> Option<&[u64]> {
        let ptr = self.0.get();
        if ptr.is_null() {
            return None;
        }
        // SAFETY: every non-null pointer stored via `set_raw` or monotonic-arena
        // publishers addresses a live immutable `[len: u64, w0..w_{len-1}]`
        // allocation with `len <= u32::MAX` outliving `&self`.
        let len = unsafe { *ptr } as usize;
        if len == 0 {
            Some(&[])
        } else {
            // SAFETY: `ptr` addresses `len + 1` initialized immutable `u64` words
            // outliving `&self`, so `ptr.add(1)..ptr.add(1 + len)` is valid.
            Some(unsafe { std::slice::from_raw_parts(ptr.add(1), len) })
        }
    }

    /// Borrow the target as a covariant [`U64Prefixed<'_>`] handle bound to
    /// `&self`, or `None` when null.
    #[inline(always)]
    pub fn prefixed(&self) -> Option<super::arena_h::U64Prefixed<'_>> {
        let ptr = self.0.get();
        if ptr.is_null() {
            None
        } else {
            // SAFETY: every non-null pointer stored via `set_raw` or
            // monotonic-arena publishers addresses a live immutable
            // `[len: u64, w0..w_{len-1}]` allocation (`len <= u32::MAX`)
            // outliving `&self`.
            Some(unsafe { super::arena_h::U64Prefixed::from_ptr(ptr) })
        }
    }

    /// # Safety
    /// `ptr` is null or addresses a live immutable `[len: u64, w0..w_{len-1}]`
    /// allocation (`len <= u32::MAX`) that stays allocated and unchanged for as
    /// long as this holder or any reference lent from it can be read.
    #[inline(always)]
    pub unsafe fn set_raw(&self, ptr: *const u64) {
        self.0.set(ptr);
    }
}

impl super::CppDefault for LengthPrefixedU64Link {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

const _: () = assert!(
    std::mem::size_of::<LengthPrefixedU64Link>() == size_of::<usize>()
        && std::mem::align_of::<LengthPrefixedU64Link>() == size_of::<usize>()
);

type LinkBrand<T, K> = PhantomData<(fn(T) -> T, K)>;
// Added by the types-owners lane: a link inside a record that is copied by
// value (the analyzer's Conversion).
/// A C++ pointer member of a Copy value record, to a graph record. Unlike
/// Link it is Copy, so a copy of the holder copies the link, and it has no
/// setter: the field is private and the only constructors are null and the
/// unsafe new, so safe code can copy, compare and read a link but never make
/// one that addresses anything else. new's contract is the type's invariant:
/// a nonnull target is a graph record that stays live, in place and
/// unchanged outside its Cells for as long as any copy of the link can be
/// read. So get can lend the target for as long as the borrow of the link.
/// (A copy kept past the graph is the residual promise, as for Slice.)
///
/// Invariant in `T` (the zero-sized `fn(T) -> T` marker): the setters store
/// through a shared projection to this field, so a covariant `T` would let
/// the projection name the field at a supertype and store a target the
/// declared type reads back too long. `K` is the link's kind, as for
/// [`Link`]: [`reach::ByTarget`] (the default) or [`reach::Narrow`]
/// ([`RefValueLink`]).
///
/// (These examples use the [`RefValueLink`] kind, whose setter takes any
/// `&U`, so that only the variance in `T` decides.)
///
/// ```
/// use urc_memory::arena_link::RefValueLink;
/// use urc_memory::node::DraftVal;
/// struct Rec<'a> {
///     link: RefValueLink<&'a u64>,
/// }
/// let x = 9u64;
/// let r: &u64 = &x;
/// let mut d = DraftVal::new(Rec { link: RefValueLink::null() });
/// d.set_value_link_ref(|rec| &rec.link, Some(&r));
/// assert_eq!(**d.link.get().unwrap(), 9);
/// ```
///
/// A field of `&'static u64` no longer takes a shorter one (S-N2b):
///
/// ```compile_fail,E0597
/// use urc_memory::arena_link::RefValueLink;
/// use urc_memory::node::DraftVal;
/// struct Rec {
///     link: RefValueLink<&'static u64>,
/// }
/// let leaked: &'static u64 = {
///     let short = Box::new(0x7a1_u64);
///     let r: &u64 = &short;
///     let mut d = DraftVal::new(Rec { link: RefValueLink::null() });
///     d.set_value_link_ref(|rec| &rec.link, Some(&r));
///     *d.link.get().unwrap()
/// };
/// println!("{leaked}");
/// ```
#[repr(transparent)]
pub struct ValueLink<T, K = reach::ByTarget>(*const T, LinkBrand<T, K>);

impl<T, K> Clone for ValueLink<T, K> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, K> Copy for ValueLink<T, K> {}

impl<T, K> ValueLink<T, K> {
    /// A null link.
    #[inline(always)]
    pub const fn null() -> Self {
        Self(std::ptr::null(), PhantomData)
    }

    /// A link holding target.
    ///
    /// # Safety
    /// target is null or addresses a graph record that stays live, at its
    /// address and unchanged but through its Cells, for as long as any copy
    /// of this link can be read.
    #[inline(always)]
    pub const unsafe fn new(target: *const T) -> Self {
        Self(target, PhantomData)
    }

    /// The target, or None for a null link.
    #[inline(always)]
    pub fn get(&self) -> Option<&T> {
        // SAFETY: new's contract: a nonnull target is live, unmoved and
        // shareable for as long as this copy of the link can be read, which
        // covers this borrow of it.
        unsafe { self.0.as_ref() }
    }

    /// The target's identity (null for a null link), as the C++ pointer.
    #[inline(always)]
    pub const fn ptr(&self) -> *const T {
        self.0
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl<T> ValueLink<T> {
    /// The target as a graph record handle, or None for a null link. Unlike
    /// get, the handle keeps the stored pointer, so it can be downcast or
    /// inspected for extended trailing data.
    #[inline(always)]
    pub fn handle(&self) -> Option<super::derived::GraphRef<'_, T>>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        // SAFETY: new's contract: null or a T that stays live, in place and
        // changed only through its cells while this copy of the link can be
        // read (which covers this borrow of it), stored as its whole record's
        // address with that record's provenance: GraphRef's invariant.
        unsafe { super::derived::GraphRef::from_nullable(self.0) }
    }
}

// Added by the forms-2 lane: a link to a graph record of a Derived hierarchy
// (an entity), read as a handle that keeps the record's provenance.
impl<T> Link<T> {
    /// The target as a graph record handle, or None for a null link. Unlike
    /// get, the handle keeps the stored pointer, so it can be downcast.
    #[inline(always)]
    pub fn handle(&self) -> Option<super::derived::GraphRef<'_, T>>
    where
        T: LinkTarget<Reach = reach::Whole>,
    {
        // SAFETY: set's contract: null or a T that stays live, in place and
        // changed only through its cells while the holder can be read (which
        // covers this borrow of it), stored as its whole record's address
        // with that record's provenance: GraphRef's invariant.
        unsafe { super::derived::GraphRef::from_nullable(self.0.get()) }
    }
}

// C++ default-initialization leaves the pointer in a copyable link indeterminate.
impl<T, K> super::CppDefault for ValueLink<T, K> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
union WordOrPtr {
    bits: u64,
    ptr: *const (),
}

const TAGGED_EMPTY: u8 = 0;
const TAGGED_WORD: u8 = 1;
const TAGGED_NODE: u8 = 2;
const TAGGED_P0: u8 = 3;
const TAGGED_P1: u8 = 4;
const TAGGED_P2: u8 = 5;
const TAGGED_P3: u8 = 6;
const TAGGED_P4: u8 = 7;
const TAGGED_P5: u8 = 8;
const TAGGED_P6: u8 = 9;
const TAGGED_P7: u8 = 10;
const TAGGED_GRAPH: u8 = 11;

/// 16-byte `#[repr(C)]` interior-mutable tagged word/pointer cell packing two
/// 1-byte metadata fields (`head0`, `head1`) and one 4-byte metadata field
/// (`tail`) alongside a private discriminant tag and an 8-byte word/pointer
/// union that preserves full strict-provenance pointer identity.
///
/// Tag `0` is the zero-initialized empty state (`bits == 0` / null pointer),
/// tag `1` is a `u64` word, tag `2` is a polymorphic AST [`Node<N0>`], and
/// tags `3..=10` are statically typed immutable arena links `&P0 .. &P7`.
/// Neither `Copy` nor `Clone`: non-null pointer arms are only installed via
/// [`crate::arena_h::ArenaNode`] publishers (or `unsafe` raw setters), tying
/// every borrowed target to the stationary holder's lifetime.
///
/// Invariant in every arm type: those publishers store through a shared
/// projection to this field, so a covariant arm would let the projection
/// name the field at a supertype and store a target the declared type reads
/// back too long. The heads and tail are plain public fields.
///
/// ```compile_fail,E0597
/// use urc_memory::arena_h::MonotonicArenaStorage;
/// use urc_memory::arena_link::TaggedWordCell;
/// use std::cell::Cell;
/// struct Rec {
///     w: TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, (), &'static u64>,
/// }
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0x7c0_u64);
///     let r: &u64 = &b;
///     let mut storage = MonotonicArenaStorage::new();
///     let arena = storage.monotonic();
///     let empty = TaggedWordCell::empty(Cell::new(0), Cell::new(0), Cell::new(0));
///     let node = arena.alloc_node(Rec { w: empty }).unwrap();
///     node.set_tagged_p0(|rec| &rec.w, Some(&r));
///     leaked = *node.as_ref().w.p0().unwrap();
/// }
/// println!("{leaked}");
/// ```
#[repr(C)]
pub struct TaggedWordCell<
    H0,
    H1,
    Tail,
    N0 = (),
    P0 = (),
    P1 = (),
    P2 = (),
    P3 = (),
    P4 = (),
    P5 = (),
    P6 = (),
    P7 = (),
    G0 = (),
> {
    pub head0: H0,
    pub head1: H1,
    tag: Cell<u8>,
    _pad: u8,
    pub tail: Tail,
    payload: Cell<WordOrPtr>,
    #[allow(clippy::type_complexity)]
    _arms: std::marker::PhantomData<(
        *mut N0,
        *mut P0,
        *mut P1,
        *mut P2,
        *mut P3,
        *mut P4,
        *mut P5,
        *mut P6,
        *mut P7,
        *mut G0,
    )>,
}

macro_rules! tagged_ptr_arm {
    ($get:ident, $ptr:ident, $set_raw:ident, $ty:ident, $tag:expr) => {
        #[inline(always)]
        pub fn $get(&self) -> Option<&$ty> {
            let tag = self.tag.get();
            if tag == TAGGED_EMPTY {
                return None;
            }
            if tag != $tag {
                tagged_word_tag_mismatch();
            }
            // SAFETY: `$tag` is written exclusively with a non-null pointer to
            // a live, shareable `$ty` valid for at least this holder's borrow.
            Some(unsafe { &*self.payload.get().ptr.cast::<$ty>() })
        }

        #[inline(always)]
        pub fn $ptr(&self) -> *const $ty {
            let tag = self.tag.get();
            if tag == TAGGED_EMPTY {
                return std::ptr::null();
            }
            if tag != $tag {
                tagged_word_tag_mismatch();
            }
            // SAFETY: `$tag` stores a pointer in `payload.ptr`.
            unsafe { self.payload.get().ptr.cast::<$ty>() }
        }

        /// # Safety
        /// `ptr` is null or addresses a live, shareable value valid for at
        /// least as long as this holder can be read.
        #[inline(always)]
        pub unsafe fn $set_raw(&self, ptr: *const $ty) {
            if ptr.is_null() {
                self.clear();
            } else {
                self.tag.set($tag);
                self.payload.set(WordOrPtr { ptr: ptr.cast() });
            }
        }
    };
}

impl<H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
    TaggedWordCell<H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
{
    #[inline(always)]
    pub const fn empty(head0: H0, head1: H1, tail: Tail) -> Self {
        Self {
            head0,
            head1,
            tag: Cell::new(TAGGED_EMPTY),
            _pad: 0,
            tail,
            payload: Cell::new(WordOrPtr { bits: 0 }),
            _arms: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.tag.set(TAGGED_EMPTY);
        self.payload.set(WordOrPtr { bits: 0 });
    }

    #[inline(always)]
    pub fn word(&self) -> u64 {
        let tag = self.tag.get();
        if tag > TAGGED_WORD {
            tagged_word_tag_mismatch();
        }
        // SAFETY: `TAGGED_EMPTY` stores `bits: 0` and `TAGGED_WORD` stores `u64`.
        unsafe { self.payload.get().bits }
    }

    #[inline(always)]
    pub fn set_word(&self, bits: u64) {
        self.tag.set(TAGGED_WORD);
        self.payload.set(WordOrPtr { bits });
    }

    #[inline(always)]
    pub fn node(&self) -> Option<super::node::Node<'_, N0>> {
        let tag = self.tag.get();
        if tag == TAGGED_EMPTY {
            return None;
        }
        if tag != TAGGED_NODE {
            tagged_word_tag_mismatch();
        }
        // SAFETY: `TAGGED_NODE` is written exclusively with a non-null linked
        // AST node pointer valid for at least this holder's borrow.
        Some(unsafe { super::node::Node::from_ptr(self.payload.get().ptr.cast::<N0>().cast_mut()) })
    }

    #[inline(always)]
    pub fn node_ptr(&self) -> *const N0 {
        let tag = self.tag.get();
        if tag == TAGGED_EMPTY {
            return std::ptr::null();
        }
        if tag != TAGGED_NODE {
            tagged_word_tag_mismatch();
        }
        // SAFETY: `TAGGED_NODE` stores a pointer in `payload.ptr`.
        unsafe { self.payload.get().ptr.cast::<N0>() }
    }

    /// # Safety
    /// `ptr` is null or a linked AST node with full record provenance valid for
    /// at least as long as this holder can be read.
    #[inline(always)]
    pub unsafe fn set_node_raw(&self, ptr: *const N0) {
        if ptr.is_null() {
            self.clear();
        } else {
            self.tag.set(TAGGED_NODE);
            self.payload.set(WordOrPtr { ptr: ptr.cast() });
        }
    }

    #[inline(always)]
    pub fn graph(&self) -> Option<super::derived::GraphRef<'_, G0>> {
        let tag = self.tag.get();
        if tag == TAGGED_EMPTY {
            return None;
        }
        if tag != TAGGED_GRAPH {
            tagged_word_tag_mismatch();
        }
        // SAFETY: `TAGGED_GRAPH` is written exclusively with a non-null whole-record
        // `GraphRef` pointer valid for at least this holder's borrow.
        Some(unsafe { super::derived::GraphRef::from_ptr(self.payload.get().ptr.cast::<G0>()) })
    }

    #[inline(always)]
    pub fn graph_ptr(&self) -> *const G0 {
        let tag = self.tag.get();
        if tag == TAGGED_EMPTY {
            return std::ptr::null();
        }
        if tag != TAGGED_GRAPH {
            tagged_word_tag_mismatch();
        }
        // SAFETY: `TAGGED_GRAPH` stores a pointer in `payload.ptr`.
        unsafe { self.payload.get().ptr.cast::<G0>() }
    }

    /// # Safety
    /// `ptr` is null or a whole-record `GraphRef` target (including any
    /// `Derived` or `ExtendedRecord` provenance) valid for at least as long as
    /// this holder can be read.
    #[inline(always)]
    pub unsafe fn set_graph_raw(&self, ptr: *const G0) {
        if ptr.is_null() {
            self.clear();
        } else {
            self.tag.set(TAGGED_GRAPH);
            self.payload.set(WordOrPtr { ptr: ptr.cast() });
        }
    }

    tagged_ptr_arm!(p0, p0_ptr, set_p0_raw, P0, TAGGED_P0);
    tagged_ptr_arm!(p1, p1_ptr, set_p1_raw, P1, TAGGED_P1);
    tagged_ptr_arm!(p2, p2_ptr, set_p2_raw, P2, TAGGED_P2);
    tagged_ptr_arm!(p3, p3_ptr, set_p3_raw, P3, TAGGED_P3);
    tagged_ptr_arm!(p4, p4_ptr, set_p4_raw, P4, TAGGED_P4);
    tagged_ptr_arm!(p5, p5_ptr, set_p5_raw, P5, TAGGED_P5);
    tagged_ptr_arm!(p6, p6_ptr, set_p6_raw, P6, TAGGED_P6);
    tagged_ptr_arm!(p7, p7_ptr, set_p7_raw, P7, TAGGED_P7);
}

impl<H0: Copy, H1: Copy, Tail: Copy, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
    TaggedWordCell<Cell<H0>, Cell<H1>, Cell<Tail>, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
{
    /// # Safety
    /// Any pointer stored in `src`'s active arm must remain valid for at least
    /// as long as `self`'s stationary holder can be read.
    #[inline(always)]
    pub(crate) unsafe fn copy_raw_from(&self, src: &Self) {
        self.head0.set(src.head0.get());
        self.head1.set(src.head1.get());
        self.tail.set(src.tail.get());
        self.tag.set(src.tag.get());
        self.payload.set(src.payload.get());
    }
}

impl<H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0> super::CppDefault
    for TaggedWordCell<H0, H1, Tail, N0, P0, P1, P2, P3, P4, P5, P6, P7, G0>
{
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

const _: () = assert!(
    std::mem::size_of::<
        TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>,
    >() == 16
        && std::mem::align_of::<
            TaggedWordCell<Cell<u8>, Cell<u8>, Cell<u32>, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8>,
        >() == 8
);

#[cold]
#[inline(never)]
fn tagged_word_tag_mismatch() -> ! {
    panic!("TaggedWordCell arm tag mismatch")
}
