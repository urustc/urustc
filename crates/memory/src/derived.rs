//! C++ derived records: a subclass embeds its base as its first member, and
//! code recovers the subclass from the base after testing the base's kind.

use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;

/// # Safety
/// Implementors are `#[repr(C)]` records whose first member, at offset zero,
/// is a `Self::Base`, and `matches(base)` holds only for a `Self::Base` that
/// is that first member of a live `Self` (in practice: the base's private kind
/// is set only for records made as a `Self` or as a record that embeds one
/// first). Every member of `Self` that changes after the record is made is a
/// Cell, so a shared `Self` may be lent while other code updates it.
pub unsafe trait Derived {
    type Base;
    fn matches(base: &Self::Base) -> bool;
}

// Added by the forms-2 lane: a handle that keeps a graph record's provenance.
//
// A C++ entity is allocated as its full record (`FunctionEntity`) and handed
// around as a pointer to its base (`Entity*`); code tests the base's kind and
// `static_cast`s back. A Rust `&Entity` cannot stand in for that pointer: it
// covers the base's bytes only, so the record recovered from it may not be
// read (Stacked Borrows; the syntax tree's `compat::node::Node` solves the
// same problem for nodes, see `docs/port/pa33.md`, "linked nodes"). A
// `GraphRef` is the pointer itself, with the provenance of the whole record
// and a lifetime, so its kind-tested downcast is defined and safe code can
// neither keep it past the graph nor make one up.

/// A shared graph record of a `Derived` hierarchy (the entities), viewed as
/// the `T` that heads it, for `'a`.
///
/// Invariant ("graph records", the handle's form of the "shared sema
/// records" invariant stated at `Entity`): the pointer addresses a live `T`
/// that heads its allocated record (the record itself, or a record that
/// embeds the `T` first), with provenance over that whole record; for `'a`
/// the record stays live and in place, no byte of it outside a `Cell`, `Link`
/// or `Slot` is written, and no `&mut` to it exists. So the handle lends `&T`
/// for `'a`, and a downcast whose `Derived::matches` holds may read the
/// derived record.
///
/// A handle is obtained by an unsafe mint (`from_ptr`, `from_nullable`), by
/// reading a `Link` through a borrow of its holder (`Link::handle`, whose
/// `set` stores whole-record pointers), or from another handle (`downcast`,
/// `cast`, `upcast`). It is one pointer wide, and so is `Option<GraphRef>`.
#[repr(transparent)]
pub struct GraphRef<'a, T> {
    ptr: NonNull<T>,
    _graph: PhantomData<&'a T>,
}

impl<T> Clone for GraphRef<'_, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for GraphRef<'_, T> {}

impl<T> PartialEq for GraphRef<'_, T> {
    /// Identity, as C++ compares record pointers.
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
impl<T> Eq for GraphRef<'_, T> {}

impl<T> std::fmt::Debug for GraphRef<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GraphRef({:p})", self.ptr)
    }
}

impl<T> super::CppDefault for GraphRef<'_, T> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

impl<T> super::CppDefault for Option<GraphRef<'_, T>> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

impl<'a, T> GraphRef<'a, T> {
    /// A handle to the record `ptr` addresses.
    ///
    /// # Safety
    /// `ptr` is nonnull and addresses a `T` that meets the type's invariant
    /// for `'a`: it heads its allocated record, the pointer has that whole
    /// record's provenance (it is the allocation's pointer or a link's
    /// stored value, never derived from a reference to a base), and the
    /// record stays live, in place and unchanged outside its cells for `'a`.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const T) -> Self {
        Self {
            // SAFETY: the caller supplies a nonnull pointer to the head of a live
            // graph allocation, with provenance for the complete record for 'a.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast_mut()) },
            _graph: PhantomData,
        }
    }

    /// A handle, or None for null: the form for a pointer the C++ tests.
    ///
    /// # Safety
    /// `ptr` is null or meets the conditions of [`GraphRef::from_ptr`].
    #[inline(always)]
    pub const unsafe fn from_nullable(ptr: *const T) -> Option<Self> {
        match NonNull::new(ptr.cast_mut()) {
            Some(ptr) => Some(Self {
                ptr,
                _graph: PhantomData,
            }),
            None => None,
        }
    }

    /// The record's identity, as the C++ pointer: for a key, a raw callee or
    /// a store into a link (which is unsafe at the link).
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// The record's `T` for the whole of `'a`.
    #[inline(always)]
    pub const fn get(self) -> &'a T {
        // SAFETY: the type's invariant: a live T, unchanged outside its
        // cells and never exclusively borrowed for 'a.
        unsafe { self.ptr.as_ref() }
    }

    /// Whether the record is a `D` (the C++ kind test alone).
    #[inline(always)]
    pub fn is<D: Derived<Base = T>>(self) -> bool {
        D::matches(self.get())
    }

    /// The record as the derived `D`, when its base says it is one (the C++
    /// kind test and `static_cast`).
    #[inline(always)]
    pub fn downcast<D: Derived<Base = T>>(self) -> Option<GraphRef<'a, D>> {
        if D::matches(self.get()) {
            // SAFETY: the type's invariant and Derived's contract: the base
            // matches, so it is the first member of a live D, and the pointer
            // has the whole record's provenance; D's later changes are cells.
            Some(GraphRef {
                ptr: self.ptr.cast::<D>(),
                _graph: PhantomData,
            })
        } else {
            None
        }
    }

    /// The record as the derived `D`, which it is known to be (an arm of a
    /// `match` on the kind, or right after an `if` on it, where the repeated
    /// test folds away). Panics on another kind, where the C++ cast is
    /// undefined.
    #[inline(always)]
    pub fn cast<D: Derived<Base = T>>(self) -> GraphRef<'a, D> {
        match self.downcast::<D>() {
            Some(record) => record,
            None => wrong_kind(),
        }
    }

    /// Recover `&'a E` when this `GraphRef` heads an [`ExtendedRecord<T, E>`]
    /// whose sealed [`ExtTag<T, E, EXT>`] equals `EXT`; `E` is the tag's.
    #[inline(always)]
    pub fn extended_extra<E, const EXT: u8>(
        self,
        tag_field: impl for<'h> FnOnce(&'h T) -> &'h super::arena_h::ExtTag<T, E, EXT>,
    ) -> Option<&'a E> {
        const {
            assert!(EXT != 0, "a zeroed record must not read as extended");
            assert!(size_of::<T>() >= size_of::<super::arena_h::ExtTag<T, E, EXT>>());
            assert!(std::mem::offset_of!(super::arena_h::ExtendedRecord<T, E>, base) == 0);
        }
        let base_ref = self.get();
        let tag_ref = tag_field(base_ref);
        let base_addr = std::ptr::from_ref(base_ref).addr();
        let tag_addr = std::ptr::from_ref(tag_ref).addr();
        if tag_addr.wrapping_sub(base_addr)
            > size_of::<T>() - size_of::<super::arena_h::ExtTag<T, E, EXT>>()
        {
            ext_tag_outside_base();
        }
        if tag_ref.raw() != EXT {
            return None;
        }
        // SAFETY: an `ExtTag<T, E, EXT>` holds `EXT` only where an extended
        // allocator wrote it, into the base `T` at offset 0 of the
        // `ExtendedRecord<T, E>` it allocated (no tag equal to `EXT` is ever
        // held by safe code, and the tag is neither Copy nor Clone);
        // `self.ptr` heads that allocation with its provenance for `'a`.
        unsafe {
            Some(
                &(*self
                    .ptr
                    .as_ptr()
                    .cast::<super::arena_h::ExtendedRecord<T, E>>())
                .extra,
            )
        }
    }

    /// The record as the derived `D`, untested: for a hot function in which
    /// the C++ casts on a fact a kind test would only repeat.
    ///
    /// # Safety
    /// The kind must satisfy `D::matches`. The handle then addresses the head
    /// of a live D with provenance for the complete record, as Derived requires.
    #[inline(always)]
    pub unsafe fn downcast_unchecked<D: Derived<Base = T>>(self) -> GraphRef<'a, D> {
        debug_assert!(D::matches(self.get()), "downcast to another record kind");
        GraphRef {
            ptr: self.ptr.cast::<D>(),
            _graph: PhantomData,
        }
    }
}

#[cold]
#[inline(never)]
fn wrong_kind() -> ! {
    panic!("graph record cast to a record of another kind")
}

#[cold]
#[inline(never)]
fn ext_tag_outside_base() -> ! {
    panic!("ExtTag must lie inside base record")
}

impl<'a, D: Derived> GraphRef<'a, D> {
    /// The record as its base (the C++ implicit conversion). The pointer keeps
    /// its provenance, so the base handle downcasts again.
    #[inline(always)]
    pub const fn upcast(self) -> GraphRef<'a, D::Base> {
        GraphRef {
            ptr: self.ptr.cast::<D::Base>(),
            _graph: PhantomData,
        }
    }
}

impl<T> Deref for GraphRef<'_, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        // SAFETY: the type's invariant: a live T, unchanged outside its cells
        // for 'a, which outlives this borrow.
        unsafe { self.ptr.as_ref() }
    }
}

const _: () = assert!(size_of::<GraphRef<'static, u8>>() == size_of::<*mut u8>());
const _: () = assert!(size_of::<Option<GraphRef<'static, u8>>>() == size_of::<*mut u8>());

// --- Zero-`unsafe impl` family hierarchy primitives ---

pub(crate) mod family_sealed {
    /// The layout facts behind [`super::PrefixOf`]: `Self` is the `#[repr(C)]`
    /// offset-0 prefix of `Full`. Implemented only in this crate, and only
    /// structurally (a type is its own prefix; a record's base is a prefix of
    /// the record), so no other crate can state one.
    pub trait PrefixSealed<Full> {}
    pub trait EntityTagSealed {}
    pub trait AstTagSealed {}
    /// The crate's permission to stamp an entity tag. No path outside this
    /// crate names the type, so no code outside it can call a function that
    /// takes one.
    pub struct Mint(pub(crate) ());
}

/// Zero-sized marker with a no-op `Drop` so `needs_drop::<T>()` is `true` for
/// every `EntityBase` and every `EntityRecord` over one. The crate's generic
/// operations that copy a record out of a shared reference or place a
/// caller's value in an arena (`DraftVal::copy_of`, `alloc_node`,
/// `alloc_draft`, ...) reject such a type at compile time, so a base cannot
/// be copied out of its record. It has no size and no runtime effect.
///
/// It is also `!Unpin` (`PhantomPinned`), and so is every type that holds a
/// base by value other than [`StackEntity`]: an `EntityRecord`, an array or
/// tuple of them, a `ManuallyDrop` of one. `Unpin` is an auto trait, so a
/// wrapper cannot hide the marker the way `ManuallyDrop` hides drop glue,
/// and no other crate can implement it for this crate's types. The crate's
/// operations that turn a caller's shared field projection into a mutable
/// borrow (`DraftVal::sub_mut`, `FamilyDraft::sub_mut`,
/// `AppendFrozenVec::field_mut`, `split_ref_mut`) require the field to be
/// `Unpin`, so they never lend `&mut` to a base or a record ("family
/// records"). Nothing pins a record; `&mut` to one never exists, so the
/// marker changes no generated code.
struct SealedEntityMarker(std::marker::PhantomPinned);

impl Drop for SealedEntityMarker {
    #[inline(always)]
    fn drop(&mut self) {}
}

const _: () =
    assert!(size_of::<SealedEntityMarker>() == 0 && align_of::<SealedEntityMarker>() == 1);

/// Invariance in `T`, and nothing else: no size, `Send`, `Sync` and `Unpin`
/// whatever `T` is.
///
/// Every type of this module that carries a family or a record type as a
/// parameter is invariant in it. Subtyping relates distinct types that
/// coherence keeps apart (`Fam<for<'x> fn(&'x ())>` is a subtype of
/// `Fam<fn(&'static ())>`, yet each has its own `FamilySlot` impls), and a
/// family with a lifetime is a different family at each lifetime; a covariant
/// carrier would let a base, a match or a record proof of one family be used
/// as another's. Invariance admits only the identical type.
type Invariant<T> = PhantomData<fn(T) -> T>;

type FamilyBrand<F> = PhantomData<(F, fn(F) -> F)>;
/// 1-byte family-branded discriminant tag (`#[repr(transparent)]`).
///
/// Structural-match compatible when `F: PartialEq + Eq`, so `match node.kind { MyKind::A => ... }`
/// compiles directly with zero overhead. Invariant in `F` ([`Invariant`]):
/// the tag in an [`EntityBase`] names a slot of exactly that family.
#[repr(transparent)]
#[derive(PartialEq, Eq)]
pub struct KindTag<F>(pub(crate) u8, FamilyBrand<F>);

impl<F> Clone for KindTag<F> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F> Copy for KindTag<F> {}

impl<F> std::fmt::Debug for KindTag<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("KindTag").field(&self.0).finish()
    }
}

impl<F: PartialEq + Eq> PartialOrd for KindTag<F> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<F: PartialEq + Eq> Ord for KindTag<F> {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl<F> std::hash::Hash for KindTag<F> {
    #[inline(always)]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<F> KindTag<F> {
    #[inline(always)]
    pub const fn from_raw(raw: u8) -> Self {
        Self(raw, PhantomData)
    }

    #[inline(always)]
    pub const fn raw(self) -> u8 {
        self.0
    }

    /// The byte `raw` addresses, viewed as a tag of family `F`: for a record
    /// whose kind member is a plain byte to lend it as its kind tag
    /// ([`AstNode`](super::ast_node::AstNode) of a family's root).
    #[inline(always)]
    pub const fn from_ref(raw: &u8) -> &Self {
        // SAFETY: `KindTag<F>` is `#[repr(transparent)]` over its `u8` (the
        // `PhantomData` is zero-sized with alignment 1), every byte is a valid
        // tag, and neither holds a cell, so the shared view reads the same
        // initialized byte for the same lifetime and permits no write.
        unsafe { &*std::ptr::from_ref(raw).cast::<Self>() }
    }
}

impl<F> super::zeroed::Zeroed for KindTag<F> {
    const ZEROED: Self = Self::from_raw(0);
}

impl<F> super::CppDefault for KindTag<F> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

const _: () = assert!(size_of::<KindTag<()>>() == 1 && align_of::<KindTag<()>>() == 1);

/// Maps a `(Family, TAG)` pair to its unique concrete allocated record type.
/// Rust trait coherence guarantees at most one `Record` per `(Family, TAG)`.
pub trait FamilySlot<const TAG: u8> {
    type Record: Sized;
}

/// Sealed compile-time proof that `Self` is a `#[repr(C)]` offset-0 prefix of `Full`.
///
/// It holds exactly when this crate states the layout fact
/// (`family_sealed::PrefixSealed<Full>`), which it does only structurally:
/// every type is its own prefix, and the base of an `EntityRecord`,
/// `ExtendedRecord` or AST record (one to three levels deep) is a prefix of
/// the record. Another crate can neither implement the sealed trait (its
/// module is private) nor implement `PrefixOf` itself (the supertrait would
/// not hold), so no caller can claim a layout that is not there.
pub trait PrefixOf<Full>: family_sealed::PrefixSealed<Full> + Sized {}

impl<T: family_sealed::PrefixSealed<Full>, Full> PrefixOf<Full> for T {}

impl<T> family_sealed::PrefixSealed<T> for T {}

/// Compile-time-verified bitmask of tags (`0..128`) in family `F` whose concrete
/// `FamilySlot::Record` embeds `D` at byte offset 0. Invariant in `F` and `D`.
pub struct TagMatch<F, D>(u128, Invariant<(F, D)>);

impl<F, D> Clone for TagMatch<F, D> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F, D> Copy for TagMatch<F, D> {}

impl<F, D> TagMatch<F, D> {
    pub const EMPTY: Self = Self(0, PhantomData);

    /// Adjoin `TAG`, proven at compile time to allocate a `Record` that embeds
    /// `D` at byte offset 0.
    #[inline(always)]
    pub const fn with<const TAG: u8>(self) -> Self
    where
        F: FamilySlot<TAG>,
        D: PrefixOf<F::Record>,
    {
        const {
            assert!(TAG < 128, "FamilySlot tag must be < 128");
        }
        Self(self.0 | (1u128 << TAG), PhantomData)
    }

    #[inline(always)]
    pub const fn contains(self, tag: KindTag<F>) -> bool {
        let raw = tag.0;
        raw < 128 && ((self.0 >> raw) & 1) != 0
    }
}

/// Compile-time-verified bitmask of tags (`0..128`) in family `F` whose concrete
/// `FamilySlot::Record` is *identically* `T` (not a larger subtype embedding `T`).
///
/// Invariant in `F` and `T`: a record built under the proof is a `T` of
/// exactly the slot's type. (Were it covariant in `T`, a proof for
/// `Rec<'static>` would let a `Rec<'short>` be built under that tag and
/// later be read as the slot's `Rec<'static>`.)
pub struct ExactTagMatch<F, T>(u128, Invariant<(F, T)>);

impl<F, T> Clone for ExactTagMatch<F, T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F, T> Copy for ExactTagMatch<F, T> {}

impl<F, T> ExactTagMatch<F, T> {
    pub const EMPTY: Self = Self(0, PhantomData);

    /// Adjoin `TAG`, proven at compile time to allocate `T` itself.
    #[inline(always)]
    pub const fn with<const TAG: u8>(self) -> Self
    where
        F: FamilySlot<TAG, Record = T>,
    {
        const {
            assert!(TAG < 128, "FamilySlot tag must be < 128");
        }
        Self(self.0 | (1u128 << TAG), PhantomData)
    }

    #[inline(always)]
    pub const fn contains(self, tag: KindTag<F>) -> bool {
        let raw = tag.0;
        raw < 128 && ((self.0 >> raw) & 1) != 0
    }
}

// --- Entity families: records whose kind cannot be forged ---
//
// Invariant ("family records"). A value of `EntityBase<F, ..>` exists only at
// offset zero of the record that its tag names, and its tag never changes:
//
// * tag `(k, 0)`: a `<F as FamilySlot<k>>::Record`;
// * tag `(k, v)`, `v != 0`: a `<F as VariantSlot<k, v>>::Variant`, of which
//   `<F as FamilySlot<k>>::Record` is a prefix.
//
// It holds by construction. Both types have a private member, so only this
// crate builds them, and it does so in `EntityCompose::compose` alone, which
// takes a `Mint` that no other crate can name. Its callers
// (`MonotonicArena::alloc_entity`, `alloc_entity_variant`, `StackEntity::new`,
// `new_variant`) pass the tag of a slot whose record type is the very type
// they build, and build it in the place where it stays. Afterwards code
// outside this crate reaches a record only by shared reference: no `&mut` to
// a record or to a base is ever lent, neither type is `Clone`, and the marker
// keeps the crate's bitwise copies away, so a base can be neither moved out
// of its record nor duplicated beside it. The tag members are not cells.
//
// What each step rests on, for any caller:
// * "The slot's record type": `FamilySlot`/`VariantSlot` give one type per
//   tag (coherence), and every carrier of a family or a record type here
//   (`KindTag`, so `EntityBase` and every record and handle over it;
//   `ExactTagMatch`, `EntityMatch`, `TagMatch`) is invariant in it, so no
//   subtyping (lifetimes, higher-ranked function types) turns one family's
//   base, match or proof into another's. The records are also invariant in
//   their own parameters (`EntityBase` in `Body`, `EntityRecord` in `B` and
//   `E`), so a record is a subtype only of itself, and so is every handle,
//   draft or scratch entity over one (`GraphRef`, `ArenaNode`, `DraftVal`,
//   `StackEntity` are covariant in the record type, which then admits only
//   the identical type). Otherwise a record made for a slot could be used as
//   a supertype record (an `extra: for<'x> fn(&'x u8) -> &'x u8` used as
//   `fn(&'static u8) -> &'static u8`), have a field written at that type,
//   and be read back at the slot's type through a tag-tested cast.
// * "Embeds `D` first": `PrefixOf` is sealed to this crate's structural
//   facts.
// * "No `&mut` to a record or a base": records are `!Unpin` (the marker) and
//   every safe operation that turns a caller's shared projection into a
//   mutable borrow requires `Unpin`; `StackEntity` lends only `&R`.

/// How a family names its kinds: the view [`EntityBase::kind`] returns. It
/// carries no invariant; the stored tag stays this crate's.
pub trait EntityFamily {
    type Kind: Copy;
    fn kind(raw: u8) -> Self::Kind;
}

/// Maps `(Family, KIND, VARIANT)` to the record allocated for one variant of
/// a kind (`VARIANT != 0`; variant zero is the kind's own
/// [`FamilySlot::Record`]). A variant's record embeds the kind's record
/// first, which the constructors require of it.
pub trait VariantSlot<const KIND: u8, const VARIANT: u8>: FamilySlot<KIND> {
    type Variant: Sized;
}

/// Sealed: the entity records, which store their family's tag in the
/// [`EntityBase`] they begin with.
pub trait HasEntityTag: family_sealed::EntityTagSealed {
    type Family;
    fn entity_tag(&self) -> KindTag<Self::Family>;
    fn entity_variant(&self) -> u8;
}

/// The four bytes an entity record begins with: the tag (kind, then variant),
/// then two flags its family may use. Four bytes, so that construction
/// writes them as one word.
#[repr(C)]
struct EntityHead<F> {
    kind: KindTag<F>,
    variant: u8,
    flags: [Cell<bool>; 2],
}

impl<F> EntityHead<F> {
    #[inline(always)]
    fn new(kind: u8, variant: u8, flags: [bool; 2]) -> Self {
        const {
            assert!(size_of::<Self>() == 4 && align_of::<Self>() == 1);
        }
        let word = u32::from_ne_bytes([kind, variant, flags[0] as u8, flags[1] as u8]);
        // SAFETY: `Self` is four bytes without padding (asserted, and
        // `repr(C)` orders them): a `KindTag` and a `u8`, for which every
        // byte is valid, then two `Cell<bool>`. The word's bytes in memory
        // are those four in this order, and the last two come from
        // `bool as u8`, so they are 0 or 1. `transmute_copy` reads unaligned.
        unsafe { std::mem::transmute_copy::<u32, Self>(&word) }
    }
}

/// Root base record of an entity hierarchy: the tag (kind and variant, one
/// byte each, private), two flags, then `body`. Derefs to `body`.
///
/// Only this crate builds one, under the "family records" invariant above.
/// Invariant in `F` (through the tag) and in `Body`, as every record is in
/// every parameter.
#[repr(C)]
pub struct EntityBase<F, Body> {
    head: EntityHead<F>,
    pub body: Body,
    _sealed: SealedEntityMarker,
    _body: Invariant<Body>,
}

impl<F, Body> EntityBase<F, Body> {
    /// The record's kind, as its family names it.
    #[inline(always)]
    pub fn kind(&self) -> F::Kind
    where
        F: EntityFamily,
    {
        F::kind(self.head.kind.0)
    }

    /// The record's kind tag.
    #[inline(always)]
    pub const fn tag(&self) -> KindTag<F> {
        self.head.kind
    }

    /// The record's variant within its kind (zero for the kind's own record).
    #[inline(always)]
    pub const fn variant(&self) -> u8 {
        self.head.variant
    }

    /// The record's two flags, which its family names and may change.
    #[inline(always)]
    pub const fn flags(&self) -> &[Cell<bool>; 2] {
        &self.head.flags
    }
}

impl<F, Body> Deref for EntityBase<F, Body> {
    type Target = Body;

    #[inline(always)]
    fn deref(&self) -> &Body {
        &self.body
    }
}

impl<F, Body> family_sealed::EntityTagSealed for EntityBase<F, Body> {}

impl<F, Body> HasEntityTag for EntityBase<F, Body> {
    type Family = F;

    #[inline(always)]
    fn entity_tag(&self) -> KindTag<F> {
        self.head.kind
    }

    #[inline(always)]
    fn entity_variant(&self) -> u8 {
        self.head.variant
    }
}

/// A derived entity record: `base` at offset zero, then `extra`. Derefs to
/// `extra`. Only this crate builds one ("family records"). Invariant in `B`
/// and `E`.
#[repr(C)]
pub struct EntityRecord<B, E> {
    pub base: B,
    pub extra: E,
    _sealed: Invariant<(B, E)>,
}

impl<B, E> Deref for EntityRecord<B, E> {
    type Target = E;

    #[inline(always)]
    fn deref(&self) -> &E {
        &self.extra
    }
}

impl<B: family_sealed::EntityTagSealed, E> family_sealed::EntityTagSealed for EntityRecord<B, E> {}

impl<B: HasEntityTag, E> HasEntityTag for EntityRecord<B, E> {
    type Family = B::Family;

    #[inline(always)]
    fn entity_tag(&self) -> KindTag<B::Family> {
        self.base.entity_tag()
    }

    #[inline(always)]
    fn entity_variant(&self) -> u8 {
        self.base.entity_variant()
    }
}

// Link reach (`arena_link::LinkTarget`): an entity record is read back as a
// handle (its kind-tested downcast reads the record around the base), so
// every link to one lends handles and takes whole-record handles only; a
// member written from plain references to one is a `RefLink`. The leaf fixes
// the reach here because the records are its types: no other crate may
// implement the trait for them (coherence).

/// A link to an entity record takes no plain reference, so a base reached
/// as a field of a larger record is never stored where a handle is read:
///
/// ```compile_fail,E0271
/// use urc_memory::arena_link::Link;
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// use urc_memory::node::DraftVal;
/// fn narrow<'a, F: 'a>(
///     draft: &mut DraftVal<'a, Link<EntityBase<F, u8>>>,
///     record: &'a EntityRecord<EntityBase<F, u8>, u64>,
/// ) {
///     draft.set_link_ref(|l| l, Some(&record.base));
/// }
/// ```
impl<F, Body> super::arena_link::LinkTarget for EntityBase<F, Body> {
    type Reach = super::arena_link::reach::Whole;
}

/// As for [`EntityBase`]:
///
/// ```compile_fail,E0271
/// use urc_memory::arena_link::Link;
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// use urc_memory::node::DraftVal;
/// type Var<F> = EntityRecord<EntityBase<F, u8>, u64>;
/// fn narrow<'a, F: 'a>(
///     draft: &mut DraftVal<'a, Link<Var<F>>>,
///     record: &'a EntityRecord<Var<F>, u32>,
/// ) {
///     draft.set_link_ref(|l| l, Some(&record.base));
/// }
/// ```
impl<B, E> super::arena_link::LinkTarget for EntityRecord<B, E> {
    type Reach = super::arena_link::reach::Whole;
}

// The structural `PrefixOf` facts for entity records and `ExtendedRecord`s:
// both are `#[repr(C)]` with the base as their first member.
impl<B, E> family_sealed::PrefixSealed<EntityRecord<B, E>> for B {}
impl<B, E1, E2> family_sealed::PrefixSealed<EntityRecord<EntityRecord<B, E1>, E2>> for B {}
impl<B, E> family_sealed::PrefixSealed<super::arena_h::ExtendedRecord<B, E>> for B {}
impl<B, E1, E2> family_sealed::PrefixSealed<super::arena_h::ExtendedRecord<EntityRecord<B, E1>, E2>>
    for B
{
}

/// Sealed: an entity record, built from its parts. `Parts` is `(flags, body)`
/// for the root and `(base's parts, extra)` for a record.
pub trait EntityCompose: HasEntityTag + Sized {
    type Parts;

    /// The record with the given tag. Only this crate can call it (`Mint`).
    #[doc(hidden)]
    fn compose(mint: family_sealed::Mint, kind: u8, variant: u8, parts: Self::Parts) -> Self;
}

impl<F, Body> EntityCompose for EntityBase<F, Body> {
    type Parts = ([bool; 2], Body);

    #[inline(always)]
    fn compose(_: family_sealed::Mint, kind: u8, variant: u8, parts: Self::Parts) -> Self {
        Self {
            head: EntityHead::new(kind, variant, parts.0),
            body: parts.1,
            _sealed: SealedEntityMarker(std::marker::PhantomPinned),
            _body: PhantomData,
        }
    }
}

impl<B: EntityCompose, E> EntityCompose for EntityRecord<B, E> {
    type Parts = (B::Parts, E);

    #[inline(always)]
    fn compose(mint: family_sealed::Mint, kind: u8, variant: u8, parts: Self::Parts) -> Self {
        Self {
            base: B::compose(mint, kind, variant, parts.0),
            extra: parts.1,
            _sealed: PhantomData,
        }
    }
}

/// The record of kind `kind`, whose slot `exact` proves to be `R`. Panics on
/// a kind outside `exact`.
#[inline(always)]
pub(crate) fn compose_entity<R: EntityCompose>(
    kind: KindTag<R::Family>,
    exact: ExactTagMatch<R::Family, R>,
    parts: R::Parts,
) -> R {
    if !exact.contains_folded(kind) {
        wrong_entity_kind();
    }
    R::compose(family_sealed::Mint(()), kind.0, 0, parts)
}

/// The record of variant `(KIND, VARIANT)`.
#[inline(always)]
pub(crate) fn compose_entity_variant<const KIND: u8, const VARIANT: u8, R>(parts: R::Parts) -> R
where
    R: EntityCompose,
    R::Family: VariantSlot<KIND, VARIANT, Variant = R>,
    <R::Family as FamilySlot<KIND>>::Record: PrefixOf<R>,
{
    const {
        assert!(VARIANT != 0, "variant zero is the kind's own record");
    }
    R::compose(family_sealed::Mint(()), KIND, VARIANT, parts)
}

#[cold]
#[inline(never)]
fn wrong_entity_kind() -> ! {
    panic!("entity record allocated with a kind of another record type")
}

/// Whether bit `raw` of `set` is set, written so that a constant set costs
/// what the comparison written by hand does: a run of adjacent tags (one tag
/// included) is a range compare, and a set below 64 a 64-bit test.
#[inline(always)]
pub(crate) const fn tag_set_contains(set: u128, raw: u8) -> bool {
    if set == 0 {
        return false;
    }
    let low = set.trailing_zeros();
    let run = set >> low;
    if run & run.wrapping_add(1) == 0 {
        (raw as u32).wrapping_sub(low) < run.trailing_ones()
    } else if set >> 64 == 0 {
        raw < 64 && ((set as u64 >> raw) & 1) != 0
    } else {
        raw < 128 && ((set >> raw) & 1) != 0
    }
}

impl<F, T> ExactTagMatch<F, T> {
    /// `contains`, as [`tag_set_contains`] evaluates it.
    #[inline(always)]
    pub(crate) const fn contains_folded(self, tag: KindTag<F>) -> bool {
        tag_set_contains(self.0, tag.0)
    }
}

/// The tags at which a record is a `D`: every variant of some kinds, and at
/// most one single variant. Each tag is adjoined with a compile-time proof
/// that the record allocated for it embeds `D` at offset zero.
///
/// Invariant in `F` and `D`: a match proven against one family's slots is
/// never accepted as another family's.
pub struct EntityMatch<F, D> {
    kinds: u128,
    // `kind | variant << 8`; zero for none (a variant is never zero).
    variant: u16,
    _family: Invariant<(F, D)>,
}

impl<F, D> Clone for EntityMatch<F, D> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F, D> Copy for EntityMatch<F, D> {}

impl<F, D> EntityMatch<F, D> {
    pub const NONE: Self = Self {
        kinds: 0,
        variant: 0,
        _family: PhantomData,
    };

    /// Adjoin every record of kind `KIND`: its own record embeds `D` first,
    /// and so does each of its variants, which embed that record first.
    #[inline(always)]
    pub const fn kind<const KIND: u8>(self) -> Self
    where
        F: FamilySlot<KIND>,
        D: PrefixOf<F::Record>,
    {
        const {
            assert!(KIND < 128, "FamilySlot tag must be < 128");
        }
        Self {
            kinds: self.kinds | (1u128 << KIND),
            variant: self.variant,
            _family: PhantomData,
        }
    }

    /// Adjoin the records of variant `(KIND, VARIANT)`, which embed `D` first.
    #[inline(always)]
    pub const fn variant<const KIND: u8, const VARIANT: u8>(self) -> Self
    where
        F: VariantSlot<KIND, VARIANT>,
        D: PrefixOf<<F as VariantSlot<KIND, VARIANT>>::Variant>,
    {
        const {
            assert!(VARIANT != 0, "variant zero is the kind's own record");
        }
        assert!(self.variant == 0, "one variant per match");
        Self {
            kinds: self.kinds,
            variant: KIND as u16 | (VARIANT as u16) << 8,
            _family: PhantomData,
        }
    }

    /// Whether a record tagged `(kind, variant)` is a `D`. With a constant
    /// set this is one compare: of the kind for a single kind or a run of
    /// adjacent kinds, of both bytes for a variant.
    #[inline(always)]
    pub const fn matches(self, kind: KindTag<F>, variant: u8) -> bool {
        let kind = kind.0;
        tag_set_contains(self.kinds, kind)
            || (self.variant != 0 && (kind as u16 | (variant as u16) << 8) == self.variant)
    }

    // The shapes a record's match most often has. `Derived::matches` picks
    // among them when the record type is known and writes the test of that
    // shape directly.

    /// The kind of a match that is every record of one kind.
    const fn one_kind(self) -> Option<u8> {
        if self.variant == 0 && self.kinds.count_ones() == 1 {
            Some(self.kinds.trailing_zeros() as u8)
        } else {
            None
        }
    }

    /// The kinds of a match that is every record of two kinds.
    const fn two_kinds(self) -> Option<(u8, u8)> {
        if self.variant == 0 && self.kinds.count_ones() == 2 {
            Some((
                self.kinds.trailing_zeros() as u8,
                (127 - self.kinds.leading_zeros()) as u8,
            ))
        } else {
            None
        }
    }

    /// The tag bytes, kind first, of a match that is one variant.
    const fn one_variant(self) -> Option<u16> {
        if self.kinds == 0 && self.variant != 0 {
            Some(self.variant)
        } else {
            None
        }
    }
}

/// Safe counterpart to [`Derived`]: an entity record `EntityRecord<B, E>`
/// that states the tags at which a record is one becomes a `Derived` of its
/// base `B`. The family is the trait's parameter so that a crate can state
/// this for the records of its own family.
pub trait SafeDerived<F>: Sized {
    const MATCH: EntityMatch<F, Self>;
}

// SAFETY:
// 1. `EntityRecord<B, E>` is `#[repr(C)]` with `base: B` first.
// 2. `B: HasEntityTag` is sealed and implemented only for `EntityBase` and
//    the `EntityRecord`s over it, so `matches` reads the tag of the
//    `EntityBase` at offset zero of `base`. By "family records" `base` is at
//    offset zero of the record that tag names.
// 3. `MATCH` holds only tags adjoined with a proof that the record allocated
//    for them embeds `Self` at offset zero: `kind::<K>()` requires
//    `Self: PrefixOf<Record(K)>`, and every variant of `K` embeds `Record(K)`
//    first; `variant::<K, V>()` requires `Self: PrefixOf<Variant(K, V)>`. So
//    a matching base heads a record that begins with a `Self`. `PrefixOf`
//    is sealed to structural facts, and `EntityMatch` is invariant in the
//    family, so the proof is about the slots of `B::Family` itself.
// 4. Records are lent by shared reference only, so every member that changes
//    after the record is made is a cell.
unsafe impl<B, E> Derived for EntityRecord<B, E>
where
    B: HasEntityTag,
    Self: SafeDerived<B::Family>,
{
    type Base = B;

    #[inline(always)]
    fn matches(base: &B) -> bool {
        // Every arm computes `MATCH.matches(tag, variant)`. The conditions
        // are constants of the record type, so a record's test is the one
        // straight-line compare of its arm, as written by hand: a test that
        // branches on the constant set first optimizes differently in its
        // callers.
        let kind = base.entity_tag().0;
        if const { <Self as SafeDerived<B::Family>>::MATCH.one_kind().is_some() } {
            kind == const {
                match <Self as SafeDerived<B::Family>>::MATCH.one_kind() {
                    Some(kind) => kind,
                    None => 0,
                }
            }
        } else if const {
            <Self as SafeDerived<B::Family>>::MATCH
                .two_kinds()
                .is_some()
        } {
            let (first, second) = const {
                match <Self as SafeDerived<B::Family>>::MATCH.two_kinds() {
                    Some(kinds) => kinds,
                    None => (0, 0),
                }
            };
            kind == first || kind == second
        } else if const {
            <Self as SafeDerived<B::Family>>::MATCH
                .one_variant()
                .is_some()
        } {
            u16::from_le_bytes([kind, base.entity_variant()])
                == const {
                    match <Self as SafeDerived<B::Family>>::MATCH.one_variant() {
                        Some(tag) => tag,
                        None => 0,
                    }
                }
        } else {
            <Self as SafeDerived<B::Family>>::MATCH
                .matches(base.entity_tag(), base.entity_variant())
        }
    }
}

/// A complete entity record held by value (on the stack, for a scratch
/// entity). It never lends `&mut R` and never gives up a part of the record,
/// which keeps "family records" for it as an arena does.
#[repr(transparent)]
pub struct StackEntity<R>(R);

/// A `StackEntity` is `Unpin` although its record is not: a `&mut` to the
/// whole holder lends nothing of the record (no `DerefMut`, no accessor), so
/// swapping or replacing it moves complete records of one type, which keeps
/// "family records". Holders of a scratch entity stay `Unpin` with it.
impl<R> Unpin for StackEntity<R> {}

impl<R> StackEntity<R> {
    /// The record of kind `kind`, whose slot `exact` proves to be `R`. Panics
    /// on a kind outside `exact`.
    #[inline(always)]
    pub fn new(
        kind: KindTag<R::Family>,
        exact: ExactTagMatch<R::Family, R>,
        parts: R::Parts,
    ) -> Self
    where
        R: EntityCompose,
    {
        Self(compose_entity(kind, exact, parts))
    }

    /// The record of variant `(KIND, VARIANT)`.
    #[inline(always)]
    pub fn new_variant<const KIND: u8, const VARIANT: u8>(parts: R::Parts) -> Self
    where
        R: EntityCompose,
        R::Family: VariantSlot<KIND, VARIANT, Variant = R>,
        <R::Family as FamilySlot<KIND>>::Record: PrefixOf<R>,
    {
        Self(compose_entity_variant::<KIND, VARIANT, R>(parts))
    }

    #[inline(always)]
    pub fn as_graph_ref(&self) -> GraphRef<'_, R> {
        // SAFETY: `self.0` is a complete live `R`, in place and never mutably
        // borrowed while `&self` is live, and the pointer has provenance over
        // all of it.
        unsafe { GraphRef::from_ptr(&self.0) }
    }
}

impl<R> Deref for StackEntity<R> {
    type Target = R;

    #[inline(always)]
    fn deref(&self) -> &R {
        &self.0
    }
}

/// Sealing checks: the constructions the "family records" invariant excludes
/// do not compile.
///
/// A base cannot be written as a literal (its tag is private):
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, KindTag};
/// struct Fam;
/// let forged: EntityBase<Fam, ()> = EntityBase {
///     head: (KindTag::<Fam>::from_raw(1), 0u8, [false; 2]),
///     body: (),
/// };
/// ```
///
/// Nor can a record around a base that the caller supplies:
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// struct Fam;
/// fn forge(base: EntityBase<Fam, ()>) -> EntityRecord<EntityBase<Fam, ()>, u8> {
///     EntityRecord { base, extra: 0 }
/// }
/// ```
///
/// The composing function needs the crate's `Mint`:
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, EntityCompose};
/// struct Fam;
/// let forged = <EntityBase<Fam, ()> as EntityCompose>::compose(
///     urc_memory::derived::family_sealed::Mint(()),
///     1,
///     0,
///     ([false; 2], ()),
/// );
/// ```
///
/// A record does not go through the generic arena allocation, which would
/// accept a base alone (the marker gives every record drop glue):
/// ```compile_fail
/// use urc_memory::arena_h::MonotonicArenaStorage;
/// use urc_memory::derived::{EntityBase, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// impl FamilySlot<1> for Fam {
///     type Record = Base;
/// }
/// let scratch = StackEntity::<Base>::new(
///     KindTag::from_raw(1),
///     ExactTagMatch::EMPTY.with::<1>(),
///     ([false; 2], 7),
/// );
/// let mut storage = MonotonicArenaStorage::new();
/// let _ = storage.monotonic().alloc_node(scratch);
/// ```
///
/// And a base cannot be copied out of the record it heads:
/// ```compile_fail,E0277
/// use urc_memory::derived::{EntityBase, EntityRecord, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// use urc_memory::node::DraftVal;
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Wide = EntityRecord<Base, [u64; 4]>;
/// impl FamilySlot<1> for Fam {
///     type Record = Wide;
/// }
/// let scratch = StackEntity::<Wide>::new(
///     KindTag::from_raw(1),
///     ExactTagMatch::EMPTY.with::<1>(),
///     (([false; 2], 7), [0; 4]),
/// );
/// let _bare = DraftVal::copy_of(&scratch.base);
/// ```
///
/// A variant must embed its kind's record first:
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, EntityRecord, FamilySlot, StackEntity, VariantSlot};
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Kind = EntityRecord<Base, [u64; 4]>;
/// type Other = EntityRecord<Base, u8>;
/// impl FamilySlot<1> for Fam {
///     type Record = Kind;
/// }
/// impl VariantSlot<1, 1> for Fam {
///     type Variant = Other;
/// }
/// let _ = StackEntity::<Other>::new_variant::<1, 1>((([false; 2], 7), 0));
/// ```
///
/// A match cannot claim a tag whose record does not begin with the type:
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, EntityMatch, EntityRecord, FamilySlot};
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Wide = EntityRecord<Base, [u64; 4]>;
/// impl FamilySlot<1> for Fam {
///     type Record = Base;
/// }
/// const WRONG: EntityMatch<Fam, Wide> = EntityMatch::NONE.kind::<1>();
/// ```
#[cfg(doc)]
pub struct FamilySealingChecks;

/// The invariants "family records" rests on for any caller, each pinned by a
/// program another crate cannot compile (with the error it must fail with).
///
/// **`PrefixOf` is sealed.** Another crate cannot state a prefix, for its own
/// type or a fundamental wrapper of one:
/// ```compile_fail,E0277
/// use urc_memory::derived::{EntityBase, EntityRecord, PrefixOf};
/// struct Fam;
/// struct Lie;
/// impl PrefixOf<EntityRecord<EntityBase<Fam, ()>, u8>> for Lie {}
/// ```
/// ```compile_fail,E0277
/// use urc_memory::derived::{EntityBase, EntityRecord, PrefixOf};
/// struct Fam;
/// struct Lie;
/// impl PrefixOf<EntityRecord<EntityBase<Fam, ()>, u8>> for Box<Lie> {}
/// ```
/// and cannot name the sealed trait that holds the facts:
/// ```compile_fail,E0603
/// struct Lie;
/// impl urc_memory::derived::family_sealed::PrefixSealed<u8> for Lie {}
/// ```
///
/// **`EntityTagSealed` has no blanket impl.** Only the leaf's records carry
/// an entity tag:
/// ```compile_fail,E0277
/// use urc_memory::derived::{HasEntityTag, KindTag};
/// struct Fam;
/// struct Mine(u8);
/// impl HasEntityTag for Mine {
///     type Family = Fam;
///     fn entity_tag(&self) -> KindTag<Fam> { KindTag::from_raw(self.0) }
///     fn entity_variant(&self) -> u8 { 0 }
/// }
/// ```
/// ```compile_fail,E0277
/// fn tagged<T: urc_memory::derived::HasEntityTag>() {}
/// tagged::<u64>();
/// ```
///
/// **Every carrier of a family or record type is invariant in it.**
/// `for<'x> fn(&'x ())` is a subtype of `fn(&'static ())`; a covariant
/// carrier would turn one family's (or record's) value into the other's:
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, GraphRef};
/// type Hr = for<'x> fn(&'x ());
/// type St = fn(&'static ());
/// fn widen<'g>(b: GraphRef<'g, EntityBase<Hr, ()>>) -> GraphRef<'g, EntityBase<St, ()>> { b }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::KindTag;
/// fn widen(k: KindTag<for<'x> fn(&'x ())>) -> KindTag<fn(&'static ())> { k }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::EntityMatch;
/// fn widen(m: EntityMatch<for<'x> fn(&'x ()), ()>) -> EntityMatch<fn(&'static ()), ()> { m }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::EntityMatch;
/// fn widen(m: EntityMatch<(), for<'x> fn(&'x ())>) -> EntityMatch<(), fn(&'static ())> { m }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::ExactTagMatch;
/// fn widen(m: ExactTagMatch<for<'x> fn(&'x ()), ()>) -> ExactTagMatch<fn(&'static ()), ()> { m }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::ExactTagMatch;
/// fn widen(m: ExactTagMatch<(), for<'x> fn(&'x ())>) -> ExactTagMatch<(), fn(&'static ())> { m }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::TagMatch;
/// fn widen(m: TagMatch<for<'x> fn(&'x ()), ()>) -> TagMatch<fn(&'static ()), ()> { m }
/// ```
/// A family with a lifetime is a different family at each lifetime:
/// ```compile_fail
/// use urc_memory::derived::EntityBase;
/// struct Fam<'a>(&'a ());
/// fn shorten<'g, 'a, 'b: 'a>(b: &'g EntityBase<Fam<'b>, ()>) -> &'g EntityBase<Fam<'a>, ()> { b }
/// ```
/// A record is invariant in its own parameters, so it, and every handle,
/// draft or scratch entity over it, is a subtype only of itself:
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// fn widen(r: EntityRecord<EntityBase<Fam, ()>, Hr>) -> EntityRecord<EntityBase<Fam, ()>, St> { r }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::EntityBase;
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// fn widen(b: EntityBase<Fam, Hr>) -> EntityBase<Fam, St> { b }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// type Inner<X> = EntityRecord<EntityBase<Fam, ()>, X>;
/// fn widen(r: EntityRecord<Inner<Hr>, u8>) -> EntityRecord<Inner<St>, u8> { r }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, EntityRecord, StackEntity};
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// type Rec<X> = EntityRecord<EntityBase<Fam, ()>, X>;
/// fn widen(s: StackEntity<Rec<Hr>>) -> StackEntity<Rec<St>> { s }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, EntityRecord, GraphRef};
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// type Rec<X> = EntityRecord<EntityBase<Fam, ()>, X>;
/// fn widen<'g>(g: GraphRef<'g, Rec<Hr>>) -> GraphRef<'g, Rec<St>> { g }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::arena_h::ArenaNode;
/// use urc_memory::derived::{EntityBase, EntityRecord};
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// type Rec<X> = EntityRecord<EntityBase<Fam, ()>, X>;
/// fn widen<'g>(n: ArenaNode<'g, Rec<Hr>>) -> ArenaNode<'g, Rec<St>> { n }
/// ```
/// ```compile_fail,E0308
/// use urc_memory::derived::{EntityBase, EntityRecord, StackEntity};
/// use urc_memory::node::DraftVal;
/// use std::mem::ManuallyDrop;
/// struct Fam;
/// type Hr = for<'x> fn(&'x u8) -> &'x u8;
/// type St = fn(&'static u8) -> &'static u8;
/// type Rec<X> = ManuallyDrop<StackEntity<EntityRecord<EntityBase<Fam, ()>, X>>>;
/// fn widen(d: DraftVal<'static, Rec<Hr>>) -> DraftVal<'static, Rec<St>> { d }
/// ```
/// ```compile_fail
/// use urc_memory::derived::{EntityBase, EntityRecord, StackEntity};
/// struct Fam;
/// type Rec<'a> = EntityRecord<EntityBase<Fam, ()>, &'a String>;
/// fn shorten<'a>(s: StackEntity<Rec<'static>>) -> StackEntity<Rec<'a>> { s }
/// ```
///
/// **No `&mut` to a base or a record.** The projections that lend `&mut`
/// refuse them, also behind a safe reference conversion, and another crate
/// cannot make them `Unpin`:
/// ```compile_fail,E0277
/// use urc_memory::derived::{EntityBase, EntityRecord, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// use urc_memory::node::DraftVal;
/// use std::mem::ManuallyDrop;
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Rec = EntityRecord<Base, u8>;
/// impl FamilySlot<1> for Fam { type Record = Rec; }
/// let rec = StackEntity::<Rec>::new(KindTag::from_raw(1), ExactTagMatch::EMPTY.with::<1>(), (([false; 2], 1), 2));
/// let mut draft = DraftVal::<'static, _>::new(ManuallyDrop::new(rec));
/// let _base = draft.sub_mut(|r| &r.base);
/// ```
/// ```compile_fail,E0277
/// use urc_memory::derived::{EntityBase, EntityRecord, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// use urc_memory::node::DraftVal;
/// use std::mem::ManuallyDrop;
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Rec = EntityRecord<Base, u8>;
/// impl FamilySlot<1> for Fam { type Record = Rec; }
/// let rec = StackEntity::<Rec>::new(KindTag::from_raw(1), ExactTagMatch::EMPTY.with::<1>(), (([false; 2], 1), 2));
/// let mut draft = DraftVal::<'static, _>::new(ManuallyDrop::new(rec));
/// let _base = draft.sub_mut(|r| std::array::from_ref(&r.base));
/// ```
/// ```compile_fail,E0277
/// use urc_memory::append_frozen::AppendFrozenVec;
/// use urc_memory::derived::{EntityBase, EntityRecord, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Rec = EntityRecord<Base, u8>;
/// impl FamilySlot<1> for Fam { type Record = Rec; }
/// struct Obj { strings: Vec<u8>, record: StackEntity<Rec> }
/// let record = StackEntity::<Rec>::new(KindTag::from_raw(1), ExactTagMatch::EMPTY.with::<1>(), (([false; 2], 1), 2));
/// let mut objects = vec![Obj { strings: Vec::new(), record }];
/// let mut frozen = AppendFrozenVec::new(&mut objects, |o| &o.strings);
/// let _base = frozen.field_mut(0, |o| &o.record.base);
/// ```
/// ```compile_fail,E0277
/// use urc_memory::append_frozen::AppendFrozenVec;
/// use urc_memory::derived::{EntityBase, EntityRecord, ExactTagMatch, FamilySlot, KindTag, StackEntity};
/// struct Fam;
/// type Base = EntityBase<Fam, u64>;
/// type Rec = EntityRecord<Base, u8>;
/// impl FamilySlot<1> for Fam { type Record = Rec; }
/// struct Obj { strings: Vec<u8>, record: StackEntity<Rec> }
/// let record = StackEntity::<Rec>::new(KindTag::from_raw(1), ExactTagMatch::EMPTY.with::<1>(), (([false; 2], 1), 2));
/// let mut objects = vec![Obj { strings: Vec::new(), record }];
/// let mut frozen = AppendFrozenVec::new(&mut objects, |o| &o.strings);
/// let _pair = frozen.split_ref_mut(0, |o| &o.strings, |o| &o.record.base);
/// ```
/// ```compile_fail,E0117
/// use urc_memory::derived::EntityBase;
/// struct Fam;
/// impl Unpin for EntityBase<Fam, ()> {}
/// ```
///
/// **A draft runs no code when dropped**, so a `Drop` impl of a drafted type
/// cannot read a spelling or link after its arena is gone (a build error, at
/// monomorphization):
/// ```compile_fail,E0080
/// use urc_memory::arena_slots::HashedSpelling;
/// use urc_memory::node::DraftVal;
/// struct Holder(HashedSpelling);
/// impl Drop for Holder {
///     fn drop(&mut self) {}
/// }
/// let _draft = DraftVal::<'static, _>::new(Holder(HashedSpelling::EMPTY));
/// ```
/// ```compile_fail,E0080
/// use urc_memory::arena_slots::HashedSpelling;
/// use urc_memory::node::DraftVal;
/// use urc_memory::zeroed::Zeroed;
/// struct Holder(HashedSpelling);
/// impl Drop for Holder {
///     fn drop(&mut self) {}
/// }
/// impl Zeroed for Holder {
///     const ZEROED: Self = Holder(HashedSpelling::EMPTY);
/// }
/// let _draft: DraftVal<'static, Holder> = Zeroed::ZEROED;
/// ```
/// The same for a link field, whichever constructor made the draft:
/// ```compile_fail,E0080
/// use urc_memory::arena_link::Link;
/// use urc_memory::node::DraftVal;
/// use urc_memory::zeroed::Zeroed;
/// struct Holder(Link<u64>);
/// impl Drop for Holder {
///     fn drop(&mut self) {}
/// }
/// impl Zeroed for Holder {
///     const ZEROED: Self = Holder(Link::null());
/// }
/// let _draft = DraftVal::<'static, Holder>::zeroed();
/// ```
/// ```compile_fail,E0080
/// use urc_memory::CppDefault;
/// use urc_memory::arena_link::Link;
/// use urc_memory::node::DraftVal;
/// use std::mem::MaybeUninit;
/// struct Holder(Link<u64>);
/// impl Drop for Holder {
///     fn drop(&mut self) {}
/// }
/// impl CppDefault for Holder {
///     fn cpp_default() -> MaybeUninit<Self> {
///         MaybeUninit::new(Holder(Link::null()))
///     }
/// }
/// let _draft = <DraftVal<'static, Holder> as CppDefault>::cpp_default();
/// ```
#[cfg(doc)]
pub struct FamilySoundnessChecks;

// `StackEntity` stays `Unpin` (its record does not), so holders of a scratch
// entity keep their `Unpin` and their `noalias` borrows.
const _: () = {
    const fn unpin<T: Unpin>() {}
    unpin::<StackEntity<EntityRecord<EntityBase<(), u64>, u64>>>();
};

#[cfg(test)]
mod safe_derived_tests {
    use super::*;
    use crate::arena_h::MonotonicArenaStorage;
    use crate::arena_link::Link;
    use std::cell::Cell;

    struct TestFam;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct TestKind(u8);
    impl EntityFamily for TestFam {
        type Kind = TestKind;
        fn kind(raw: u8) -> TestKind {
            TestKind(raw)
        }
    }

    const K_TYPEDEF: u8 = 4;
    const K_VAR: u8 = 5;
    const K_PARAM: u8 = 8;
    const K_CONCEPT: u8 = 11;
    const K_PRED: u8 = 12;
    const K_GROUP_A: u8 = 20;
    const K_GROUP_B: u8 = 21;
    const K_GROUP_C: u8 = 23;
    const K_MIXED: u8 = 30;
    const K_MIXED_BASE: u8 = 31;
    const V_BINDING: u8 = 1;
    const V_ANON: u8 = 2;
    const V_NAMED: u8 = 3;
    const V_MIXED: u8 = 7;

    type TestEntity = EntityBase<TestFam, [usize; 3]>;

    #[repr(C)]
    struct VarFields {
        flags: [Cell<u8>; 30],
        align_req: Cell<u32>,
        words: [usize; 6],
    }
    type TestVar = EntityRecord<TestEntity, VarFields>;

    #[repr(C)]
    struct AnonFields {
        object: usize,
        field: usize,
    }
    type TestAnon = EntityRecord<TestVar, AnonFields>;
    type TestBinding = EntityRecord<TestVar, [usize; 5]>;
    type TestNamed = EntityRecord<TestVar, Link<u64>>;
    type TestPred = EntityRecord<TestEntity, [usize; 10]>;
    type TestConcept = EntityRecord<TestPred, ()>;

    impl FamilySlot<K_TYPEDEF> for TestFam {
        type Record = TestEntity;
    }
    impl FamilySlot<K_PARAM> for TestFam {
        type Record = TestEntity;
    }
    impl FamilySlot<K_VAR> for TestFam {
        type Record = TestVar;
    }
    impl VariantSlot<K_VAR, V_BINDING> for TestFam {
        type Variant = TestBinding;
    }
    impl VariantSlot<K_VAR, V_ANON> for TestFam {
        type Variant = TestAnon;
    }
    impl VariantSlot<K_VAR, V_NAMED> for TestFam {
        type Variant = TestNamed;
    }
    impl FamilySlot<K_CONCEPT> for TestFam {
        type Record = TestConcept;
    }
    impl FamilySlot<K_PRED> for TestFam {
        type Record = TestPred;
    }

    // Matches of the general shape: three kinds, and a kind with a variant
    // of another kind.
    type TestGroup = EntityRecord<TestEntity, [usize; 2]>;
    type TestMixed = EntityRecord<TestEntity, usize>;
    type TestMixedVariant = EntityRecord<TestMixed, usize>;
    impl FamilySlot<K_GROUP_A> for TestFam {
        type Record = TestGroup;
    }
    impl FamilySlot<K_GROUP_B> for TestFam {
        type Record = TestGroup;
    }
    impl FamilySlot<K_GROUP_C> for TestFam {
        type Record = TestGroup;
    }
    impl FamilySlot<K_MIXED> for TestFam {
        type Record = TestMixed;
    }
    impl FamilySlot<K_MIXED_BASE> for TestFam {
        type Record = TestEntity;
    }
    impl VariantSlot<K_MIXED_BASE, V_MIXED> for TestFam {
        type Variant = TestMixedVariant;
    }
    impl SafeDerived<TestFam> for TestGroup {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE
            .kind::<K_GROUP_A>()
            .kind::<K_GROUP_B>()
            .kind::<K_GROUP_C>();
    }
    impl SafeDerived<TestFam> for TestMixed {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE
            .kind::<K_MIXED>()
            .variant::<K_MIXED_BASE, V_MIXED>();
    }
    impl SafeDerived<TestFam> for TestMixedVariant {
        const MATCH: EntityMatch<TestFam, Self> =
            EntityMatch::NONE.variant::<K_MIXED_BASE, V_MIXED>();
    }
    const GROUP: ExactTagMatch<TestFam, TestGroup> = ExactTagMatch::EMPTY
        .with::<K_GROUP_A>()
        .with::<K_GROUP_B>()
        .with::<K_GROUP_C>();
    const MIXED: ExactTagMatch<TestFam, TestMixed> = ExactTagMatch::EMPTY.with::<K_MIXED>();
    const MIXED_BASE: ExactTagMatch<TestFam, TestEntity> =
        ExactTagMatch::EMPTY.with::<K_MIXED_BASE>();

    impl SafeDerived<TestFam> for TestVar {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE.kind::<K_VAR>();
    }
    impl SafeDerived<TestFam> for TestBinding {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE.variant::<K_VAR, V_BINDING>();
    }
    impl SafeDerived<TestFam> for TestAnon {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE.variant::<K_VAR, V_ANON>();
    }
    impl SafeDerived<TestFam> for TestNamed {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE.variant::<K_VAR, V_NAMED>();
    }
    impl SafeDerived<TestFam> for TestPred {
        const MATCH: EntityMatch<TestFam, Self> =
            EntityMatch::NONE.kind::<K_PRED>().kind::<K_CONCEPT>();
    }
    impl SafeDerived<TestFam> for TestConcept {
        const MATCH: EntityMatch<TestFam, Self> = EntityMatch::NONE.kind::<K_CONCEPT>();
    }

    const PLAIN: ExactTagMatch<TestFam, TestEntity> =
        ExactTagMatch::EMPTY.with::<K_TYPEDEF>().with::<K_PARAM>();
    const VAR: ExactTagMatch<TestFam, TestVar> = ExactTagMatch::EMPTY.with::<K_VAR>();
    const PRED: ExactTagMatch<TestFam, TestPred> = ExactTagMatch::EMPTY.with::<K_PRED>();
    const CONCEPT: ExactTagMatch<TestFam, TestConcept> = ExactTagMatch::EMPTY.with::<K_CONCEPT>();

    // The sizes of the compiler's records: the tag takes no room.
    const _: () = {
        assert!(size_of::<TestEntity>() == 32 && align_of::<TestEntity>() == 8);
        assert!(std::mem::offset_of!(TestEntity, head) == 0);
        assert!(std::mem::offset_of!(TestEntity, body) == 8);
        assert!(size_of::<TestVar>() == 120 && align_of::<TestVar>() == 8);
        assert!(size_of::<TestAnon>() == 136 && align_of::<TestAnon>() == 8);
        assert!(size_of::<TestBinding>() == 160 && align_of::<TestBinding>() == 8);
        assert!(size_of::<TestNamed>() == 128);
        assert!(size_of::<TestPred>() == 112 && align_of::<TestPred>() == 8);
        assert!(size_of::<TestConcept>() == 112 && align_of::<TestConcept>() == 8);
        assert!(size_of::<StackEntity<TestVar>>() == 120);
        assert!(std::mem::needs_drop::<TestEntity>());
        assert!(std::mem::needs_drop::<TestVar>());
        assert!(std::mem::needs_drop::<TestAnon>());
    };

    fn entity_parts(flag: bool, words: [usize; 3]) -> ([bool; 2], [usize; 3]) {
        ([flag, false], words)
    }

    fn var_fields(tag: usize) -> VarFields {
        VarFields {
            flags: std::array::from_fn(|i| Cell::new(i as u8)),
            align_req: Cell::new(tag as u32),
            words: [tag; 6],
        }
    }

    #[test]
    fn arena_records_downcast_by_kind_and_variant_pass_miri() {
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();

        let typedef = arena
            .alloc_entity(
                KindTag::from_raw(K_TYPEDEF),
                PLAIN,
                entity_parts(false, [1, 2, 3]),
            )
            .unwrap();
        let parameter = arena
            .alloc_entity(
                KindTag::from_raw(K_PARAM),
                PLAIN,
                entity_parts(true, [4, 5, 6]),
            )
            .unwrap();
        assert_eq!(typedef.kind(), TestKind(K_TYPEDEF));
        assert_eq!(parameter.kind(), TestKind(K_PARAM));
        assert_eq!(parameter.variant(), 0);
        assert!(parameter.flags()[0].get());
        assert_eq!(parameter[2], 6);
        for plain in [typedef, parameter] {
            let handle = plain.as_graph_ref();
            assert!(handle.downcast::<TestVar>().is_none());
            assert!(handle.downcast::<TestPred>().is_none());
        }

        let var = arena
            .alloc_entity(
                KindTag::from_raw(K_VAR),
                VAR,
                (entity_parts(true, [10, 20, 30]), var_fields(77)),
            )
            .unwrap();
        let binding = arena
            .alloc_entity_variant::<K_VAR, V_BINDING, TestBinding>((
                (entity_parts(false, [1, 1, 1]), var_fields(88)),
                [9, 8, 7, 6, 5],
            ))
            .unwrap();
        let anon = arena
            .alloc_entity_variant::<K_VAR, V_ANON, TestAnon>((
                (entity_parts(false, [2, 2, 2]), var_fields(99)),
                AnonFields {
                    object: 0x1111,
                    field: 0x2222,
                },
            ))
            .unwrap();
        let named = arena
            .alloc_entity_variant::<K_VAR, V_NAMED, TestNamed>((
                (entity_parts(false, [3, 3, 3]), var_fields(11)),
                Link::null(),
            ))
            .unwrap();
        let word = arena.alloc_node(0xfeed_u64).unwrap();
        named.set_link(|n| &n.extra, Some(word));

        // The plain variable is a variable and none of its variants.
        let entity: GraphRef<'_, TestEntity> = var.as_graph_ref().upcast();
        assert_eq!(entity.kind(), TestKind(K_VAR));
        assert!(entity.is::<TestVar>());
        let back = entity.downcast::<TestVar>().unwrap();
        assert_eq!(back.align_req.get(), 77);
        assert_eq!(back.words, [77; 6]);
        assert_eq!(back.flags[29].get(), 29);
        assert!(back.downcast::<TestBinding>().is_none());
        assert!(back.downcast::<TestAnon>().is_none());
        assert!(back.downcast::<TestNamed>().is_none());
        assert!(entity.downcast::<TestPred>().is_none());

        // Each variant is a variable and exactly its own variant, from the
        // root and from the variable alike.
        let entity: GraphRef<'_, TestEntity> = binding.as_graph_ref().upcast().upcast();
        assert_eq!(entity.variant(), V_BINDING);
        let as_var = entity.cast::<TestVar>();
        assert_eq!(as_var.align_req.get(), 88);
        assert_eq!(as_var.cast::<TestBinding>().extra, [9, 8, 7, 6, 5]);
        assert!(as_var.downcast::<TestAnon>().is_none());
        assert!(as_var.downcast::<TestNamed>().is_none());

        let entity: GraphRef<'_, TestEntity> = anon.as_graph_ref().upcast().upcast();
        let as_var = entity.cast::<TestVar>();
        let as_anon = as_var.cast::<TestAnon>();
        assert_eq!((as_anon.object, as_anon.field), (0x1111, 0x2222));
        assert_eq!(as_anon.base.words, [99; 6]);
        assert!(as_var.downcast::<TestBinding>().is_none());

        let entity: GraphRef<'_, TestEntity> = named.as_graph_ref().upcast().upcast();
        let as_named = entity.cast::<TestVar>().cast::<TestNamed>();
        assert_eq!(as_named.get().extra.get().copied(), Some(0xfeed));

        // A record stored in a link of its root type keeps the whole record.
        let holder = arena.alloc_node(Link::<TestEntity>::null()).unwrap();
        holder.set_link(|h| h, Some(anon.upcast().upcast()));
        let linked = holder.as_ref().handle().unwrap();
        assert_eq!(linked.cast::<TestVar>().cast::<TestAnon>().field, 0x2222);
        assert_eq!(holder.as_ref().get_as::<TestVar>().unwrap().words, [99; 6]);

        // A concept is a predicate; a predicate alone is no concept.
        let pred = arena
            .alloc_entity(
                KindTag::from_raw(K_PRED),
                PRED,
                (entity_parts(false, [5, 6, 7]), [42; 10]),
            )
            .unwrap();
        let concept = arena
            .alloc_entity(
                KindTag::from_raw(K_CONCEPT),
                CONCEPT,
                ((entity_parts(false, [7, 8, 9]), [99; 10]), ()),
            )
            .unwrap();
        let entity: GraphRef<'_, TestEntity> = pred.as_graph_ref().upcast();
        let as_pred = entity.cast::<TestPred>();
        assert_eq!(as_pred.extra, [42; 10]);
        assert!(as_pred.downcast::<TestConcept>().is_none());
        assert!(entity.downcast::<TestVar>().is_none());
        let entity: GraphRef<'_, TestEntity> = concept.as_graph_ref().upcast().upcast();
        let as_pred = entity.cast::<TestPred>();
        assert_eq!(as_pred.extra, [99; 10]);
        assert!(as_pred.downcast::<TestConcept>().is_some());
        assert_eq!(
            concept.upcast().downcast::<TestConcept>().unwrap().base[0],
            99
        );
    }

    #[test]
    fn arena_certifies_entity_records_pass_miri() {
        // `own_ref` / `own_graph` take entity records, whose sealing marker
        // gives them (no-op) drop glue.
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        let anon = arena
            .alloc_entity_variant::<K_VAR, V_ANON, TestAnon>((
                (entity_parts(false, [2, 2, 2]), var_fields(99)),
                AnonFields {
                    object: 0x1111,
                    field: 0x2222,
                },
            ))
            .unwrap();
        let entity: GraphRef<'_, TestEntity> = anon.as_graph_ref().upcast().upcast();
        // The certified node keeps the whole record.
        let owned = arena.own_graph(entity);
        let var = owned.cast::<TestVar>();
        assert_eq!(var.cast::<TestAnon>().field, 0x2222);
        var.align_req.set(3);
        assert_eq!(anon.base.align_req.get(), 3);
        // A certified reference to the base writes its cells only.
        let base = arena.own_ref(&anon.as_ref().base.base);
        base.as_ref().flags()[0].set(true);
        assert!(anon.base.base.flags()[0].get());
    }

    #[test]
    fn entity_links_lend_handles_and_graph_of_takes_records_pass_miri() {
        // Entity records are `Whole` link targets: a link to one stores a
        // handle and lends a handle that downcasts. `graph_of` accepts them
        // (no-op drop glue) and re-derives a whole-record handle from a plain
        // reference to the base.
        struct Holder {
            entity: Link<TestEntity>,
        }
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        let anon = arena
            .alloc_entity_variant::<K_VAR, V_ANON, TestAnon>((
                (entity_parts(false, [4, 5, 6]), var_fields(7)),
                AnonFields {
                    object: 0x3333,
                    field: 0x4444,
                },
            ))
            .unwrap();
        let base: &TestEntity = &anon.as_ref().base.base;
        let recovered = arena.graph_of(base);
        let var = recovered.downcast::<TestVar>().unwrap();
        assert_eq!(var.downcast::<TestAnon>().unwrap().object, 0x3333);
        let holder = arena
            .alloc_node(Holder {
                entity: Link::null(),
            })
            .unwrap();
        holder.set_link_graph(|h| &h.entity, Some(recovered));
        let read = holder.as_ref().entity.handle().unwrap();
        assert_eq!(
            read.downcast::<TestVar>()
                .unwrap()
                .downcast::<TestAnon>()
                .unwrap()
                .field,
            0x4444
        );
        assert!(
            read.downcast::<TestVar>()
                .unwrap()
                .downcast::<TestBinding>()
                .is_none()
        );
    }

    #[test]
    #[should_panic]
    fn arena_refuses_a_stack_entity() {
        let mut storage = MonotonicArenaStorage::new();
        let scratch = StackEntity::<TestVar>::new(
            KindTag::from_raw(K_VAR),
            VAR,
            (entity_parts(true, [10, 20, 30]), var_fields(77)),
        );
        let _ = storage.monotonic().own_ref(&*scratch);
    }

    #[test]
    fn stack_entities_downcast_pass_miri() {
        let scratch = StackEntity::<TestVar>::new(
            KindTag::from_raw(K_VAR),
            VAR,
            (entity_parts(true, [10, 20, 30]), var_fields(77)),
        );
        let var_ref: GraphRef<'_, TestVar> = scratch.as_graph_ref();
        let ent_ref: GraphRef<'_, TestEntity> = var_ref.upcast();
        assert_eq!(ent_ref.tag().raw(), K_VAR);
        assert!(ent_ref.flags()[0].get());
        assert_eq!(ent_ref[2], 30);
        assert!(ent_ref.downcast::<TestPred>().is_none());
        let back = ent_ref.downcast::<TestVar>().unwrap();
        assert_eq!(back.align_req.get(), 77);
        assert!(back.downcast::<TestAnon>().is_none());
        assert!(back.downcast::<TestBinding>().is_none());
        // Cells of the scratch record change through the handle.
        back.align_req.set(5);
        ent_ref.flags()[0].set(false);
        assert_eq!(scratch.align_req.get(), 5);
        assert!(!scratch.base.flags()[0].get());

        let anon = StackEntity::<TestAnon>::new_variant::<K_VAR, V_ANON>((
            (entity_parts(false, [1, 2, 3]), var_fields(88)),
            AnonFields {
                object: 0x1111,
                field: 0x2222,
            },
        ));
        let ent: GraphRef<'_, TestEntity> = anon.as_graph_ref().upcast().upcast();
        let var = ent.cast::<TestVar>();
        assert!(var.downcast::<TestBinding>().is_none());
        let alias = var.cast::<TestAnon>();
        assert_eq!(alias.object, 0x1111);
        assert_eq!(alias.field, 0x2222);
    }

    #[test]
    #[should_panic(expected = "a kind of another record type")]
    fn a_kind_of_another_record_type_is_refused() {
        let mut storage = MonotonicArenaStorage::new();
        // K_VAR's record is TestVar, not the bare base: nothing is allocated.
        let _ = storage.monotonic().alloc_entity(
            KindTag::<TestFam>::from_raw(K_VAR),
            PLAIN,
            entity_parts(false, [0; 3]),
        );
    }

    #[test]
    #[should_panic(expected = "a kind of another record type")]
    fn an_unassigned_kind_is_refused() {
        let _ = StackEntity::<TestEntity>::new(
            KindTag::<TestFam>::from_raw(200),
            PLAIN,
            entity_parts(false, [0; 3]),
        );
    }

    #[test]
    fn tag_sets_agree_with_the_bit_test() {
        let sets: [u128; 12] = [
            0,
            1,
            1 << 5,
            1 << 127,
            0b11 << 11,
            0b111 << 125,
            (1 << 4) | (1 << 8),
            (1 << 4) | (1 << 100),
            u128::MAX,
            u128::MAX >> 1,
            u128::MAX << 1,
            0x8000_0000_0000_0001,
        ];
        for set in sets {
            for raw in 0..=255u8 {
                let expected = raw < 128 && (set >> raw) & 1 != 0;
                assert_eq!(tag_set_contains(set, raw), expected, "{set:#x} {raw}");
            }
        }
    }

    /// The head is written as one word: each of its four bytes arrives, and
    /// a flag changes alone.
    #[test]
    fn entity_head_holds_the_tag_and_both_flags_pass_miri() {
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        for flags in [[false, false], [true, false], [false, true], [true, true]] {
            let plain = arena
                .alloc_entity(KindTag::from_raw(K_PARAM), PLAIN, (flags, [7, 8, 9]))
                .unwrap();
            assert_eq!(plain.kind(), TestKind(K_PARAM));
            assert_eq!(plain.variant(), 0);
            assert_eq!([plain.flags()[0].get(), plain.flags()[1].get()], flags);
            assert_eq!(plain.body, [7, 8, 9]);
            let anon = arena
                .alloc_entity_variant::<K_VAR, V_ANON, TestAnon>((
                    ((flags, [1, 2, 3]), var_fields(5)),
                    AnonFields {
                        object: 1,
                        field: 2,
                    },
                ))
                .unwrap();
            let root = &anon.base.base;
            assert_eq!((root.tag().raw(), root.variant()), (K_VAR, V_ANON));
            assert_eq!([root.flags()[0].get(), root.flags()[1].get()], flags);
            root.flags()[1].set(!flags[1]);
            assert_eq!((root.tag().raw(), root.variant()), (K_VAR, V_ANON));
            assert_eq!(root.flags()[0].get(), flags[0]);
            assert_eq!(root.flags()[1].get(), !flags[1]);
            assert!(anon.as_graph_ref().upcast().upcast().is::<TestVar>());
            let scratch = StackEntity::<TestVar>::new(
                KindTag::from_raw(K_VAR),
                VAR,
                ((flags, [0; 3]), var_fields(1)),
            );
            let head = &scratch.base;
            assert_eq!((head.tag().raw(), head.variant()), (K_VAR, 0));
            assert_eq!([head.flags()[0].get(), head.flags()[1].get()], flags);
        }
    }

    /// `Derived::matches` writes the test of each shape of match directly;
    /// every shape answers as `EntityMatch::matches` does, for a record of
    /// every tag of the family.
    #[test]
    fn shaped_downcast_tests_agree_with_the_match_pass_miri() {
        let mut storage = MonotonicArenaStorage::new();
        let arena = storage.monotonic();
        let plain = |kind: u8, exact: ExactTagMatch<TestFam, TestEntity>| {
            arena
                .alloc_entity(KindTag::from_raw(kind), exact, entity_parts(false, [0; 3]))
                .unwrap()
                .as_graph_ref()
        };
        let var = || (entity_parts(false, [0; 3]), var_fields(1));
        let mut roots: Vec<GraphRef<'_, TestEntity>> = vec![
            plain(K_TYPEDEF, PLAIN),
            plain(K_PARAM, PLAIN),
            plain(K_MIXED_BASE, MIXED_BASE),
        ];
        let vars: Vec<GraphRef<'_, TestVar>> = vec![
            arena
                .alloc_entity(KindTag::from_raw(K_VAR), VAR, var())
                .unwrap()
                .as_graph_ref(),
            arena
                .alloc_entity_variant::<K_VAR, V_BINDING, TestBinding>((var(), [0; 5]))
                .unwrap()
                .as_graph_ref()
                .upcast(),
            arena
                .alloc_entity_variant::<K_VAR, V_ANON, TestAnon>((
                    var(),
                    AnonFields {
                        object: 0,
                        field: 0,
                    },
                ))
                .unwrap()
                .as_graph_ref()
                .upcast(),
            arena
                .alloc_entity_variant::<K_VAR, V_NAMED, TestNamed>((var(), Link::null()))
                .unwrap()
                .as_graph_ref()
                .upcast(),
        ];
        for &variable in &vars {
            roots.push(variable.upcast());
        }
        let pred = arena
            .alloc_entity(
                KindTag::from_raw(K_PRED),
                PRED,
                (entity_parts(false, [0; 3]), [0; 10]),
            )
            .unwrap()
            .as_graph_ref();
        let concept = arena
            .alloc_entity(
                KindTag::from_raw(K_CONCEPT),
                CONCEPT,
                ((entity_parts(false, [0; 3]), [0; 10]), ()),
            )
            .unwrap()
            .as_graph_ref();
        let preds: [GraphRef<'_, TestPred>; 2] = [pred, concept.upcast()];
        roots.extend(preds.iter().map(|p| p.upcast()));
        for kind in [K_GROUP_A, K_GROUP_B, K_GROUP_C] {
            let group = arena
                .alloc_entity(
                    KindTag::from_raw(kind),
                    GROUP,
                    (entity_parts(false, [0; 3]), [kind as usize; 2]),
                )
                .unwrap();
            roots.push(group.as_graph_ref().upcast());
        }
        let mixed = arena
            .alloc_entity(
                KindTag::from_raw(K_MIXED),
                MIXED,
                (entity_parts(false, [0; 3]), 0x30),
            )
            .unwrap();
        roots.push(mixed.as_graph_ref().upcast());
        let mixed_variant = arena
            .alloc_entity_variant::<K_MIXED_BASE, V_MIXED, TestMixedVariant>((
                (entity_parts(false, [0; 3]), 0x31),
                0x32,
            ))
            .unwrap();
        roots.push(mixed_variant.as_graph_ref().upcast().upcast());
        assert_eq!(roots.len(), 14);

        fn agrees<B, E>(base: GraphRef<'_, B>) -> bool
        where
            B: HasEntityTag,
            EntityRecord<B, E>: SafeDerived<B::Family>,
        {
            let expected = <EntityRecord<B, E> as SafeDerived<B::Family>>::MATCH
                .matches(base.entity_tag(), base.entity_variant());
            assert_eq!(base.is::<EntityRecord<B, E>>(), expected);
            expected
        }
        // One kind, two kinds, three kinds and a kind with a variant, from
        // the root; one variant and one kind, from a record.
        let mut hits = [0; 8];
        for &root in &roots {
            hits[0] += agrees::<TestEntity, VarFields>(root) as usize;
            hits[1] += agrees::<TestEntity, [usize; 10]>(root) as usize;
            hits[2] += agrees::<TestEntity, [usize; 2]>(root) as usize;
            hits[3] += agrees::<TestEntity, usize>(root) as usize;
        }
        for &variable in &vars {
            hits[4] += agrees::<TestVar, [usize; 5]>(variable) as usize;
            hits[5] += agrees::<TestVar, AnonFields>(variable) as usize;
            hits[6] += agrees::<TestVar, Link<u64>>(variable) as usize;
        }
        for &predicate in &preds {
            hits[7] += agrees::<TestPred, ()>(predicate) as usize;
        }
        assert_eq!(hits, [4, 2, 3, 2, 1, 1, 1, 1]);

        // The general shapes reach their records.
        let root: GraphRef<'_, TestEntity> = mixed_variant.as_graph_ref().upcast().upcast();
        let as_mixed = root.downcast::<TestMixed>().unwrap();
        assert_eq!(as_mixed.extra, 0x31);
        assert!(roots[2].downcast::<TestMixed>().is_none());
        let group = roots[11].downcast::<TestGroup>().unwrap();
        assert_eq!(group.extra, [K_GROUP_C as usize; 2]);
    }

    /// What the projections still lend: whole scratch records of one type,
    /// and the parts of a record that are not a base (body, extra, flags).
    /// Moving them keeps every record's tag naming its own type.
    #[test]
    fn whole_records_and_non_base_parts_move_pass_miri() {
        use crate::append_frozen::AppendFrozenVec;
        use crate::node::DraftVal;
        use std::mem::ManuallyDrop;

        let var = |n: usize| {
            StackEntity::<TestVar>::new(
                KindTag::from_raw(K_VAR),
                VAR,
                (entity_parts(n == 1, [n; 3]), var_fields(n)),
            )
        };
        fn is_plain_var(record: &StackEntity<TestVar>) -> bool {
            let root: GraphRef<'_, TestEntity> = record.as_graph_ref().upcast();
            root.is::<TestVar>()
                && root.downcast::<TestPred>().is_none()
                && record.as_graph_ref().downcast::<TestAnon>().is_none()
        }

        struct Obj {
            strings: Vec<u8>,
            record: StackEntity<TestVar>,
            spare: Option<StackEntity<TestVar>>,
        }
        let mut objects = vec![Obj {
            strings: vec![7],
            record: var(1),
            spare: Some(var(2)),
        }];
        let mut frozen = AppendFrozenVec::new(&mut objects, |o| &o.strings);
        let bytes = frozen.frozen_bytes(0);
        let old = std::mem::replace(frozen.field_mut(0, |o| &o.record), var(3));
        let spare = frozen.field_mut(0, |o| &o.spare).take().unwrap();
        assert!(is_plain_var(&old) && is_plain_var(&spare) && is_plain_var(&frozen[0].record));
        assert_eq!(frozen[0].record.words, [3; 6]);
        assert_eq!(bytes, [7]);

        let mut x = DraftVal::<'static, _>::new(ManuallyDrop::new(var(4)));
        let mut y = DraftVal::<'static, _>::new(ManuallyDrop::new(var(5)));
        std::mem::swap(x.sub_mut(|r| &r.base.body), y.sub_mut(|r| &r.base.body));
        std::mem::swap(x.sub_mut(|r| &r.extra), y.sub_mut(|r| &r.extra));
        std::mem::swap(x.sub_mut(|r| r.base.flags()), y.sub_mut(|r| r.base.flags()));
        assert!(is_plain_var(&x) && is_plain_var(&y));
        assert_eq!(
            (x.base.body, x.words, y.base.body),
            ([5; 3], [5; 6], [4; 3])
        );
        std::mem::swap(x.sub_mut(|r| &**r), y.sub_mut(|r| &**r));
        assert_eq!((x.base.body, y.base.body), ([4; 3], [5; 3]));
        assert!(is_plain_var(&x) && is_plain_var(&y));
    }

    #[test]
    fn matches_compare_kinds_and_variants() {
        let var: EntityMatch<TestFam, TestVar> = <TestVar as SafeDerived<TestFam>>::MATCH;
        for variant in [0, V_BINDING, V_ANON, V_NAMED, 200] {
            assert!(var.matches(KindTag::from_raw(K_VAR), variant));
            assert!(!var.matches(KindTag::from_raw(K_PRED), variant));
            assert!(!var.matches(KindTag::from_raw(200), variant));
        }
        let anon: EntityMatch<TestFam, TestAnon> = <TestAnon as SafeDerived<TestFam>>::MATCH;
        assert!(anon.matches(KindTag::from_raw(K_VAR), V_ANON));
        assert!(!anon.matches(KindTag::from_raw(K_VAR), 0));
        assert!(!anon.matches(KindTag::from_raw(K_VAR), V_BINDING));
        assert!(!anon.matches(KindTag::from_raw(K_PRED), V_ANON));
        assert!(!anon.matches(KindTag::from_raw(0), 0));
        let pred: EntityMatch<TestFam, TestPred> = <TestPred as SafeDerived<TestFam>>::MATCH;
        assert!(pred.matches(KindTag::from_raw(K_PRED), 0));
        assert!(pred.matches(KindTag::from_raw(K_CONCEPT), 0));
        assert!(!pred.matches(KindTag::from_raw(K_VAR), 0));
        assert!(!pred.matches(KindTag::from_raw(255), 0));
        let none: EntityMatch<TestFam, TestEntity> = EntityMatch::NONE;
        assert!(!none.matches(KindTag::from_raw(0), 0));
    }
}
