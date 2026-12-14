//! Exact-size, strict-provenance, lifetime-safe storage for constant-evaluator
//! values (`48B / align 16`) and places (`56B / align 8`).
//!
//! Uses tagged unions and packed unaligned pointer fields instead of
//! `expose_provenance` / `with_exposed_provenance`, preserving full pointer
//! provenance under Miri Stacked Borrows, Tree Borrows, and strict provenance.

use super::CppDefault;
use super::arena_h::{EraseInArena, SelfSlot};
use super::derived::GraphRef;
use super::node::Node;
use super::rewind_pool::TaggedPoolAddr;
use super::zeroed::Zeroed;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, align_of, offset_of, size_of};
use std::ptr;

const PAYLOAD_BITS: u8 = 0;
const PAYLOAD_FLOATING: u8 = 1;
const PAYLOAD_PUBLISHED: u8 = 2;
const PAYLOAD_POOL: u8 = 3;
const PAYLOAD_CARRAY: u8 = 4;
const PAYLOAD_ADDRESS: u8 = 5;

const AUX_REFERENT_PTR: u8 = 1 << 0;
const AUX_HIGH_VARIANT: u8 = 1 << 1;
const AUX_ENTITY_SHIFT: u8 = 2;
const AUX_ENTITY_MASK: u8 = 0b111 << AUX_ENTITY_SHIFT;

const ENTITY_NONE: u8 = 0;
const ENTITY_ENTITY: u8 = 1;
const ENTITY_EXPR: u8 = 2;
const ENTITY_TYPE: u8 = 3;
const ENTITY_TEMP: u8 = 4;

const PLACE_ENTITY_MASK: u8 = 0x0F;
const PLACE_VARIANT_SHIFT: u8 = 4;
const VARIANT_NONE: u8 = 0;
const VARIANT_MEMBER: u8 = 1;
const VARIANT_SELECTION: u8 = 2;

/// Typed address base carried by a constant pointer value or [`TaggedPlace`].
pub enum ConstEntityRef<'id, E, N, T, V> {
    None,
    Entity(GraphRef<'id, E>),
    Expr(Node<'id, N>),
    Type(&'id T),
    Temp(&'id V),
}

impl<E, N, T, V> Clone for ConstEntityRef<'_, E, N, T, V> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<E, N, T, V> Copy for ConstEntityRef<'_, E, N, T, V> {}

impl<E, N, T, V> Default for ConstEntityRef<'_, E, N, T, V> {
    #[inline(always)]
    fn default() -> Self {
        Self::None
    }
}

impl<'id, E, N, T, V> ConstEntityRef<'id, E, N, T, V> {
    #[inline(always)]
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    #[inline(always)]
    pub const fn as_entity(&self) -> Option<GraphRef<'id, E>> {
        match *self {
            Self::Entity(e) => Some(e),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn as_expr(&self) -> Option<Node<'id, N>> {
        match *self {
            Self::Expr(n) => Some(n),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn as_type(&self) -> Option<&'id T> {
        match *self {
            Self::Type(t) => Some(t),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn as_temp(&self) -> Option<&'id V> {
        match *self {
            Self::Temp(v) => Some(v),
            _ => None,
        }
    }

    /// Raw pointer address for identity comparison without dereferencing (`0` for `None`).
    #[inline(always)]
    pub fn raw_addr(&self) -> usize {
        match *self {
            Self::None => 0,
            Self::Entity(e) => e.as_ptr().addr(),
            Self::Expr(n) => n.as_ptr().addr(),
            Self::Type(t) => ptr::from_ref(t).addr(),
            Self::Temp(v) => ptr::from_ref(v).addr(),
        }
    }

    #[inline(always)]
    fn encode(self) -> (u8, *const c_void) {
        match self {
            Self::None => (ENTITY_NONE, ptr::null()),
            Self::Entity(e) => (ENTITY_ENTITY, e.as_ptr().cast()),
            Self::Expr(n) => (ENTITY_EXPR, n.as_ptr().cast()),
            Self::Type(t) => (ENTITY_TYPE, ptr::from_ref(t).cast()),
            Self::Temp(v) => (ENTITY_TEMP, ptr::from_ref(v).cast()),
        }
    }

    /// # Safety
    /// `(tag, ptr)` must have been produced by [`Self::encode`] (or be a
    /// completed [`SelfSlot<'id, V>`] with `ENTITY_TEMP`) for live targets
    /// valid for `'id`.
    #[inline(always)]
    unsafe fn decode(tag: u8, ptr: *const c_void) -> Self {
        match tag {
            ENTITY_NONE => Self::None,
            // SAFETY: `ENTITY_ENTITY` stores a non-null whole-record `GraphRef<'id, E>`.
            ENTITY_ENTITY => Self::Entity(unsafe { GraphRef::from_ptr(ptr.cast::<E>()) }),
            // SAFETY: `ENTITY_EXPR` stores a non-null linked `Node<'id, N>`.
            ENTITY_EXPR => Self::Expr(unsafe { Node::from_ptr(ptr.cast::<N>()) }),
            // SAFETY: `ENTITY_TYPE` stores a non-null `&'id T`.
            ENTITY_TYPE => Self::Type(unsafe { &*ptr.cast::<T>() }),
            // SAFETY: `ENTITY_TEMP` stores a non-null `&'id V`.
            ENTITY_TEMP => Self::Temp(unsafe { &*ptr.cast::<V>() }),
            _ => unreachable!("invalid ConstEntityRef tag"),
        }
    }
}

/// Typed active-union variant witness carried by a [`TaggedPlace`].
pub enum ConstVariantRef<'id, M, U> {
    None,
    Member(&'id M),
    Selection(&'id U),
}

impl<M, U> Clone for ConstVariantRef<'_, M, U> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<M, U> Copy for ConstVariantRef<'_, M, U> {}

impl<M, U> Default for ConstVariantRef<'_, M, U> {
    #[inline(always)]
    fn default() -> Self {
        Self::None
    }
}

impl<'id, M, U> ConstVariantRef<'id, M, U> {
    #[inline(always)]
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    #[inline(always)]
    pub const fn as_member(&self) -> Option<&'id M> {
        match *self {
            Self::Member(m) => Some(m),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn as_selection(&self) -> Option<&'id U> {
        match *self {
            Self::Selection(u) => Some(u),
            _ => None,
        }
    }

    /// Raw pointer address for identity comparison without dereferencing (`0` for `None`).
    #[inline(always)]
    pub fn raw_addr(&self) -> usize {
        match *self {
            Self::None => 0,
            Self::Member(m) => ptr::from_ref(m).addr(),
            Self::Selection(u) => ptr::from_ref(u).addr(),
        }
    }
}

#[repr(C, packed)]
struct UnalignedPtr<T>(*const T);

impl<T> Clone for UnalignedPtr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for UnalignedPtr<T> {}

#[repr(C)]
#[derive(Clone, Copy)]
struct CountPair {
    count: u32,
    extra: u32,
}

/// 8-byte, 4-byte-aligned union placing `(count, extra)` or an unaligned
/// `*const T` at offset 4..12 while preserving full strict pointer provenance.
#[repr(C)]
union CountOrReferent<T> {
    pair: CountPair,
    ptr: UnalignedPtr<T>,
}

impl<T> Clone for CountOrReferent<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for CountOrReferent<T> {}

#[repr(C)]
union HighWord<U> {
    bits: u64,
    variant: *const U,
}

impl<U> Clone for HighWord<U> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<U> Copy for HighWord<U> {}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawConstAddr {
    entity: *const c_void,
    offset: i64,
}

#[repr(C)]
union ConstPayloadUnion<F: Copy, V, C> {
    raw_zero: [u64; 2],
    bits: u64,
    floating: F,
    published: *const V,
    pool: TaggedPoolAddr,
    c_array: *const C,
    address: RawConstAddr,
}

impl<F: Copy, V, C> Clone for ConstPayloadUnion<F, V, C> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<F: Copy, V, C> Copy for ConstPayloadUnion<F, V, C> {}

type StoredPayload<K, R, F, E, N, T, U, C> =
    ConstPayloadUnion<F, TaggedConstStored<K, R, F, E, N, T, U, C>, C>;
/// Copyable `'id`-borrowed draft representation of a 48-byte `ConstValue`.
///
/// Erases directly into [`TaggedConstStored`] inside a monotonic `'id` arena
/// via [`EraseInArena`], without needing any wrapper newtype or `unsafe impl`
/// outside `cppgm-memory`.
#[repr(C, align(16))]
pub struct TaggedConstDraft<'id, K: Copy, R: Copy, F: Copy, E, N, T, U, C> {
    pub kind: K,
    pub root: R,
    pub flags: u8,
    payload_tag: u8,
    count_or_referent: CountOrReferent<T>,
    aux_tags: u8,
    _pad: [u8; 3],
    r#type: *const T,
    high: HighWord<U>,
    payload: StoredPayload<K, R, F, E, N, T, U, C>,
    #[allow(clippy::type_complexity)]
    _brand: PhantomData<(&'id E, &'id N, &'id T, &'id U, &'id C)>,
}

impl<K: Copy, R: Copy, F: Copy, E, N, T, U, C> Clone
    for TaggedConstDraft<'_, K, R, F, E, N, T, U, C>
{
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: Copy, R: Copy, F: Copy, E, N, T, U, C> Copy
    for TaggedConstDraft<'_, K, R, F, E, N, T, U, C>
{
}

impl<K: Copy, R: Copy, F: Copy, E, N, T, U, C> CppDefault
    for TaggedConstDraft<'_, K, R, F, E, N, T, U, C>
{
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

// A stored constant heads no derived or extended record: links lend `&` only.
impl<K: Copy, R: Copy, F: Copy, E, N, T, U, C> super::arena_link::LinkTarget
    for TaggedConstStored<K, R, F, E, N, T, U, C>
{
    type Reach = super::arena_link::reach::Narrow;
}

/// Lifetime-erased, non-`Copy` twin of [`TaggedConstDraft`] stored directly
/// inside a monotonic `'id` arena.
#[repr(C, align(16))]
pub struct TaggedConstStored<K: Copy, R: Copy, F: Copy, E, N, T, U, C> {
    kind: K,
    root: R,
    flags: u8,
    payload_tag: u8,
    count_or_referent: CountOrReferent<T>,
    aux_tags: u8,
    _pad: [u8; 3],
    r#type: *const T,
    high: HighWord<U>,
    payload: ConstPayloadUnion<F, Self, C>,
    #[allow(clippy::type_complexity)]
    _types: PhantomData<(*const E, *const N, *const T, *const U, *const C)>,
}

// SAFETY: `TaggedConstDraft` and `TaggedConstStored` have identical
// `#[repr(C, align(16))]` field lists and layouts (asserted at compile time
// below). `K: Copy`, `R: Copy`, and `F: Copy` guarantee no drop glue on
// `TaggedConstStored`. All fields of `TaggedConstStored` are private, it is
// `!Copy`/`!Clone`, and safe accessors tie every returned reference to the
// borrow of `&TaggedConstStored`.
unsafe impl<
    'id,
    K: Copy + 'id,
    R: Copy + 'id,
    F: Copy + 'id,
    E: 'id,
    N: 'id,
    T: 'id,
    U: 'id,
    C: 'id,
> EraseInArena<'id> for TaggedConstDraft<'id, K, R, F, E, N, T, U, C>
{
    type Stored = TaggedConstStored<K, R, F, E, N, T, U, C>;
}

const _: () = {
    type D = TaggedConstDraft<'static, u8, u8, u128, u8, u8, u8, u8, u8>;
    type S = TaggedConstStored<u8, u8, u128, u8, u8, u8, u8, u8>;
    assert!(size_of::<CountOrReferent<u8>>() == 8 && align_of::<CountOrReferent<u8>>() == 4);
    assert!(size_of::<D>() == 48 && align_of::<D>() == 16);
    assert!(size_of::<S>() == 48 && align_of::<S>() == 16);
    assert!(offset_of!(D, kind) == 0 && offset_of!(S, kind) == 0);
    assert!(offset_of!(D, root) == 1 && offset_of!(S, root) == 1);
    assert!(offset_of!(D, flags) == 2 && offset_of!(S, flags) == 2);
    assert!(offset_of!(D, payload_tag) == 3 && offset_of!(S, payload_tag) == 3);
    assert!(offset_of!(D, count_or_referent) == 4 && offset_of!(S, count_or_referent) == 4);
    assert!(offset_of!(D, aux_tags) == 12 && offset_of!(S, aux_tags) == 12);
    assert!(offset_of!(D, r#type) == 16 && offset_of!(S, r#type) == 16);
    assert!(offset_of!(D, high) == 24 && offset_of!(S, high) == 24);
    assert!(offset_of!(D, payload) == 32 && offset_of!(S, payload) == 32);
};

type OptionalElements<'id, K, R, F, E, N, T, U, C> =
    Option<PublishedElements<'id, K, R, F, E, N, T, U, C>>;
type PublishedElements<'id, K, R, F, E, N, T, U, C> =
    &'id [TaggedConstStored<K, R, F, E, N, T, U, C>];
type StoredEntity<'id, K, R, F, E, N, T, U, C> =
    ConstEntityRef<'id, E, N, T, TaggedConstStored<K, R, F, E, N, T, U, C>>;
type StoredSlot<'id, K, R, F, E, N, T, U, C> =
    SelfSlot<'id, TaggedConstStored<K, R, F, E, N, T, U, C>>;
impl<'id, K: Copy + 'id, R: Copy + 'id, F: Copy + 'id, E: 'id, N: 'id, T: 'id, U: 'id, C: 'id>
    TaggedConstDraft<'id, K, R, F, E, N, T, U, C>
{
    /// All-zero value matching C++ `ConstValue{}` (`PAYLOAD_BITS`, zero words).
    #[inline(always)]
    pub const fn zero() -> Self
    where
        K: Zeroed,
        R: Zeroed,
    {
        const {
            assert!(size_of::<K>() == 1 && align_of::<K>() == 1);
            assert!(size_of::<R>() == 1 && align_of::<R>() == 1);
            assert!(size_of::<Self>() == 48 && align_of::<Self>() == 16);
        }
        Self {
            kind: K::ZEROED,
            root: R::ZEROED,
            flags: 0,
            payload_tag: PAYLOAD_BITS,
            count_or_referent: CountOrReferent {
                pair: CountPair { count: 0, extra: 0 },
            },
            aux_tags: 0,
            _pad: [0; 3],
            r#type: ptr::null(),
            high: HighWord { bits: 0 },
            payload: ConstPayloadUnion { raw_zero: [0, 0] },
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn r#type(&self) -> Option<&'id T> {
        // SAFETY: `self.r#type` is null or came from `set_type(Some(&'id T))`.
        unsafe { self.r#type.as_ref() }
    }

    #[inline(always)]
    pub fn set_type(&mut self, ty: Option<&'id T>) {
        self.r#type = ty.map_or(ptr::null(), ptr::from_ref);
    }

    #[inline(always)]
    pub fn type_addr(&self) -> usize {
        self.r#type.addr()
    }

    #[inline(always)]
    pub fn count(&self) -> u32 {
        if (self.aux_tags & AUX_REFERENT_PTR) != 0 {
            0
        } else {
            // SAFETY: `AUX_REFERENT_PTR == 0` guarantees `pair` is active.
            unsafe { self.count_or_referent.pair.count }
        }
    }

    #[inline(always)]
    pub fn set_count(&mut self, count: u32) {
        if self.payload_tag == PAYLOAD_PUBLISHED {
            tagged_const_published_count();
        }
        if (self.aux_tags & AUX_REFERENT_PTR) != 0 {
            self.aux_tags &= !AUX_REFERENT_PTR;
            self.count_or_referent = CountOrReferent {
                pair: CountPair { count, extra: 0 },
            };
        } else {
            self.count_or_referent.pair.count = count;
        }
    }

    #[inline(always)]
    pub fn extra(&self) -> u32 {
        if (self.aux_tags & AUX_REFERENT_PTR) != 0 {
            0
        } else {
            // SAFETY: `AUX_REFERENT_PTR == 0` guarantees `pair` is active.
            unsafe { self.count_or_referent.pair.extra }
        }
    }

    #[inline(always)]
    pub fn set_extra(&mut self, extra: u32) {
        if (self.aux_tags & AUX_REFERENT_PTR) != 0 {
            self.aux_tags &= !AUX_REFERENT_PTR;
            self.count_or_referent = CountOrReferent {
                pair: CountPair { count: 0, extra },
            };
        } else {
            self.count_or_referent.pair.extra = extra;
        }
    }

    #[inline(always)]
    pub fn set_count_extra(&mut self, count: u32, extra: u32) {
        if self.payload_tag == PAYLOAD_PUBLISHED {
            tagged_const_published_count();
        }
        self.aux_tags &= !AUX_REFERENT_PTR;
        self.count_or_referent = CountOrReferent {
            pair: CountPair { count, extra },
        };
    }

    #[inline(always)]
    pub fn erased_referent(&self) -> Option<&'id T> {
        if (self.aux_tags & AUX_REFERENT_PTR) == 0 {
            return None;
        }
        // SAFETY: `AUX_REFERENT_PTR != 0` is installed exclusively by
        // `set_erased_referent(Some(&'id T))`, storing a non-null `&'id T` in
        // `count_or_referent.ptr` with strict provenance.
        unsafe {
            let UnalignedPtr(ptr) = self.count_or_referent.ptr;
            ptr.as_ref()
        }
    }

    #[inline(always)]
    pub fn set_erased_referent(&mut self, referent: Option<&'id T>) {
        if self.payload_tag == PAYLOAD_PUBLISHED || self.payload_tag == PAYLOAD_POOL {
            tagged_const_invalid();
        }
        match referent {
            Some(r) => {
                self.aux_tags |= AUX_REFERENT_PTR;
                self.count_or_referent = CountOrReferent {
                    ptr: UnalignedPtr(ptr::from_ref(r)),
                };
            }
            None => {
                self.aux_tags &= !AUX_REFERENT_PTR;
                self.count_or_referent = CountOrReferent {
                    pair: CountPair { count: 0, extra: 0 },
                };
            }
        }
    }

    #[inline(always)]
    pub fn high_bits(&self) -> u64 {
        if (self.aux_tags & AUX_HIGH_VARIANT) != 0 {
            tagged_const_invalid();
        }
        // SAFETY: `AUX_HIGH_VARIANT == 0` guarantees `high.bits` is active.
        unsafe { self.high.bits }
    }

    #[inline(always)]
    pub fn set_high_bits(&mut self, bits: u64) {
        self.aux_tags &= !AUX_HIGH_VARIANT;
        self.high = HighWord { bits };
    }

    #[inline(always)]
    pub fn high_variant(&self) -> Option<&'id U> {
        if (self.aux_tags & AUX_HIGH_VARIANT) == 0 {
            return None;
        }
        // SAFETY: `AUX_HIGH_VARIANT != 0` stores a non-null `&'id U` in `high.variant`.
        unsafe { self.high.variant.as_ref() }
    }

    #[inline(always)]
    pub fn high_variant_addr(&self) -> usize {
        if (self.aux_tags & AUX_HIGH_VARIANT) == 0 {
            0
        } else {
            // SAFETY: `AUX_HIGH_VARIANT != 0` guarantees `high.variant` is active.
            unsafe { self.high.variant.addr() }
        }
    }

    #[inline(always)]
    pub fn set_high_variant(&mut self, variant: Option<&'id U>) {
        match variant {
            Some(v) => {
                self.aux_tags |= AUX_HIGH_VARIANT;
                self.high = HighWord {
                    variant: ptr::from_ref(v),
                };
            }
            None => {
                self.aux_tags &= !AUX_HIGH_VARIANT;
                self.high = HighWord { bits: 0 };
            }
        }
    }

    #[inline(always)]
    pub fn bits(&self) -> u64 {
        if self.payload_tag != PAYLOAD_BITS {
            tagged_const_invalid();
        }
        // SAFETY: `PAYLOAD_BITS` guarantees `payload.bits` (or `raw_zero`) is initialized.
        unsafe { self.payload.bits }
    }

    #[inline(always)]
    pub fn set_bits(&mut self, bits: u64) {
        self.payload_tag = PAYLOAD_BITS;
        self.aux_tags &= !AUX_ENTITY_MASK;
        self.payload = ConstPayloadUnion { bits };
    }

    #[inline(always)]
    pub fn floating(&self) -> F {
        if self.payload_tag != PAYLOAD_FLOATING {
            tagged_const_invalid();
        }
        // SAFETY: `PAYLOAD_FLOATING` guarantees `payload.floating` is active.
        unsafe { self.payload.floating }
    }

    #[inline(always)]
    pub fn set_floating(&mut self, val: F) {
        self.payload_tag = PAYLOAD_FLOATING;
        self.aux_tags &= !AUX_ENTITY_MASK;
        self.payload = ConstPayloadUnion { floating: val };
    }

    #[inline(always)]
    pub fn published_elements(&self) -> OptionalElements<'id, K, R, F, E, N, T, U, C> {
        if self.payload_tag != PAYLOAD_PUBLISHED {
            return None;
        }
        let len = self.count() as usize;
        if len == 0 {
            return Some(&[]);
        }
        // SAFETY: `PAYLOAD_PUBLISHED` with `len > 0` was written exclusively by
        // `set_published_elements` with a live `&'id [TaggedConstStored<...>]`
        // of length `len`, and `set_count` / `set_erased_referent` cannot mutate
        // `count` while published.
        Some(unsafe { std::slice::from_raw_parts(self.payload.published, len) })
    }

    #[inline(always)]
    pub fn set_published_elements(
        &mut self,
        elements: PublishedElements<'id, K, R, F, E, N, T, U, C>,
    ) {
        let len = match u32::try_from(elements.len()) {
            Ok(len) => len,
            Err(_) => tagged_const_invalid(),
        };
        let extra = self.extra();
        self.aux_tags &= !(AUX_REFERENT_PTR | AUX_ENTITY_MASK);
        self.count_or_referent = CountOrReferent {
            pair: CountPair { count: len, extra },
        };
        self.payload_tag = PAYLOAD_PUBLISHED;
        self.payload = ConstPayloadUnion {
            published: if len == 0 {
                ptr::null()
            } else {
                elements.as_ptr()
            },
        };
    }

    #[inline(always)]
    pub fn pool_elements(&self) -> Option<(TaggedPoolAddr, u32)> {
        if self.payload_tag != PAYLOAD_POOL {
            return None;
        }
        // SAFETY: `PAYLOAD_POOL` guarantees `payload.pool` is active.
        Some((unsafe { self.payload.pool }, self.count()))
    }

    #[inline(always)]
    pub fn set_pool_elements(&mut self, addr: TaggedPoolAddr, count: u32) {
        let extra = self.extra();
        self.aux_tags &= !(AUX_REFERENT_PTR | AUX_ENTITY_MASK);
        self.count_or_referent = CountOrReferent {
            pair: CountPair { count, extra },
        };
        self.payload_tag = PAYLOAD_POOL;
        self.payload = ConstPayloadUnion { pool: addr };
    }

    #[inline(always)]
    pub fn set_pool_count(&mut self, count: u32) {
        if self.payload_tag != PAYLOAD_POOL || (self.aux_tags & AUX_REFERENT_PTR) != 0 {
            tagged_const_invalid();
        }
        self.count_or_referent.pair.count = count;
    }

    #[inline(always)]
    pub fn c_array(&self) -> Option<&'id C> {
        if self.payload_tag != PAYLOAD_CARRAY {
            return None;
        }
        // SAFETY: `PAYLOAD_CARRAY` stores null or `&'id C` in `payload.c_array`.
        unsafe { self.payload.c_array.as_ref() }
    }

    #[inline(always)]
    pub fn set_c_array(&mut self, c_array: Option<&'id C>) {
        self.payload_tag = PAYLOAD_CARRAY;
        self.aux_tags &= !AUX_ENTITY_MASK;
        self.payload = ConstPayloadUnion {
            c_array: c_array.map_or(ptr::null(), ptr::from_ref),
        };
    }

    #[inline(always)]
    pub fn address_entity(&self) -> StoredEntity<'id, K, R, F, E, N, T, U, C> {
        if self.payload_tag == PAYLOAD_BITS {
            return ConstEntityRef::None;
        }
        if self.payload_tag != PAYLOAD_ADDRESS {
            tagged_const_invalid();
        }
        let tag = (self.aux_tags & AUX_ENTITY_MASK) >> AUX_ENTITY_SHIFT;
        // SAFETY: `PAYLOAD_ADDRESS` guarantees `payload.address` and the entity
        // tag in `aux_tags` were installed together for live `'id` targets.
        unsafe { ConstEntityRef::decode(tag, self.payload.address.entity) }
    }

    #[inline(always)]
    pub fn address_entity_addr(&self) -> usize {
        if self.payload_tag == PAYLOAD_BITS {
            return 0;
        }
        if self.payload_tag != PAYLOAD_ADDRESS {
            tagged_const_invalid();
        }
        // SAFETY: `PAYLOAD_ADDRESS` guarantees `payload.address` is active.
        unsafe { self.payload.address.entity.addr() }
    }

    #[inline(always)]
    pub fn address_offset(&self) -> i64 {
        if self.payload_tag == PAYLOAD_BITS {
            return 0;
        }
        if self.payload_tag != PAYLOAD_ADDRESS {
            tagged_const_invalid();
        }
        // SAFETY: `PAYLOAD_ADDRESS` guarantees `payload.address` is active.
        unsafe { self.payload.address.offset }
    }

    #[inline(always)]
    pub fn set_address(&mut self, entity: StoredEntity<'id, K, R, F, E, N, T, U, C>, offset: i64) {
        let (tag, ptr) = entity.encode();
        self.payload_tag = PAYLOAD_ADDRESS;
        self.aux_tags = (self.aux_tags & !AUX_ENTITY_MASK) | (tag << AUX_ENTITY_SHIFT);
        self.payload = ConstPayloadUnion {
            address: RawConstAddr {
                entity: ptr,
                offset,
            },
        };
    }

    #[inline(always)]
    pub fn set_address_entity(&mut self, entity: StoredEntity<'id, K, R, F, E, N, T, U, C>) {
        let offset = if self.payload_tag == PAYLOAD_BITS {
            if self.bits() != 0 {
                tagged_const_invalid();
            }
            0
        } else {
            if self.payload_tag != PAYLOAD_ADDRESS {
                tagged_const_invalid();
            }
            // SAFETY: `PAYLOAD_ADDRESS` guarantees `payload.address` is active.
            unsafe { self.payload.address.offset }
        };
        self.set_address(entity, offset);
    }

    #[inline(always)]
    pub fn set_address_offset(&mut self, offset: i64) {
        if self.payload_tag == PAYLOAD_BITS {
            if self.bits() != 0 {
                tagged_const_invalid();
            }
            self.set_address(ConstEntityRef::None, offset);
        } else {
            if self.payload_tag != PAYLOAD_ADDRESS {
                tagged_const_invalid();
            }
            self.payload.address.offset = offset;
        }
    }

    /// Rebase this pointer value's target entity onto the pending stationary
    /// temporary slot being constructed by `MonotonicArena::try_alloc_erased_with_self`,
    /// preserving `address_offset()`.
    #[inline(always)]
    pub fn set_address_self_slot(&mut self, slot: StoredSlot<'id, K, R, F, E, N, T, U, C>)
    where
        K: 'id,
        R: 'id,
        F: 'id,
        E: 'id,
        N: 'id,
        T: 'id,
        U: 'id,
        C: 'id,
    {
        let offset = if self.payload_tag == PAYLOAD_BITS {
            if self.bits() != 0 {
                tagged_const_invalid();
            }
            0
        } else {
            if self.payload_tag != PAYLOAD_ADDRESS {
                tagged_const_invalid();
            }
            // SAFETY: `PAYLOAD_ADDRESS` guarantees `payload.address` is active.
            unsafe { self.payload.address.offset }
        };
        self.payload_tag = PAYLOAD_ADDRESS;
        self.aux_tags = (self.aux_tags & !AUX_ENTITY_MASK) | (ENTITY_TEMP << AUX_ENTITY_SHIFT);
        self.payload = ConstPayloadUnion {
            address: RawConstAddr {
                entity: slot.as_ptr().cast(),
                offset,
            },
        };
    }
}

impl<K: Copy, R: Copy, F: Copy, E, N, T, U, C> TaggedConstStored<K, R, F, E, N, T, U, C> {
    /// Copies this stationary stored constant into a draft tied to `&self`.
    #[inline(always)]
    pub fn to_draft(&self) -> TaggedConstDraft<'_, K, R, F, E, N, T, U, C> {
        TaggedConstDraft {
            kind: self.kind,
            root: self.root,
            flags: self.flags,
            payload_tag: self.payload_tag,
            count_or_referent: self.count_or_referent,
            aux_tags: self.aux_tags,
            _pad: self._pad,
            r#type: self.r#type,
            high: self.high,
            payload: self.payload,
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn kind(&self) -> K {
        self.kind
    }

    #[inline(always)]
    pub const fn root(&self) -> R {
        self.root
    }

    #[inline(always)]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    #[inline(always)]
    pub fn r#type(&self) -> Option<&T> {
        self.to_draft().r#type()
    }

    #[inline(always)]
    pub fn type_addr(&self) -> usize {
        self.r#type.addr()
    }

    #[inline(always)]
    pub fn count(&self) -> u32 {
        self.to_draft().count()
    }

    #[inline(always)]
    pub fn extra(&self) -> u32 {
        self.to_draft().extra()
    }

    #[inline(always)]
    pub fn erased_referent(&self) -> Option<&T> {
        self.to_draft().erased_referent()
    }

    #[inline(always)]
    pub fn high_bits(&self) -> u64 {
        self.to_draft().high_bits()
    }

    #[inline(always)]
    pub fn high_variant(&self) -> Option<&U> {
        self.to_draft().high_variant()
    }

    #[inline(always)]
    pub fn high_variant_addr(&self) -> usize {
        self.to_draft().high_variant_addr()
    }

    #[inline(always)]
    pub fn bits(&self) -> u64 {
        self.to_draft().bits()
    }

    #[inline(always)]
    pub fn floating(&self) -> F {
        self.to_draft().floating()
    }

    #[inline(always)]
    pub fn published_elements(&self) -> Option<&[Self]> {
        self.to_draft().published_elements()
    }

    #[inline(always)]
    pub fn pool_elements(&self) -> Option<(TaggedPoolAddr, u32)> {
        self.to_draft().pool_elements()
    }

    #[inline(always)]
    pub fn c_array(&self) -> Option<&C> {
        self.to_draft().c_array()
    }

    #[inline(always)]
    pub fn address_entity(&self) -> ConstEntityRef<'_, E, N, T, Self> {
        self.to_draft().address_entity()
    }

    #[inline(always)]
    pub fn address_entity_addr(&self) -> usize {
        self.to_draft().address_entity_addr()
    }

    #[inline(always)]
    pub fn address_offset(&self) -> i64 {
        self.to_draft().address_offset()
    }
}

/// Exact 56-byte, 8-byte-aligned strict-provenance replacement for `ConstPlace`.
#[repr(C)]
pub struct TaggedPlace<'id, R: Copy, E, N, T, U, M, B, V> {
    pub root: R,
    pub flags: u8,
    pub selected_union_path: bool,
    tags: u8,
    pub object: u32,
    pub generation: u32,
    pub variant_offset: u32,
    entity: *const c_void,
    pub offset: i64,
    r#type: *const T,
    bit_field: *const B,
    variant: *const c_void,
    #[allow(clippy::type_complexity)]
    _brand: PhantomData<(&'id E, &'id N, &'id T, &'id U, &'id M, &'id B, &'id V)>,
}

impl<R: Copy, E, N, T, U, M, B, V> Clone for TaggedPlace<'_, R, E, N, T, U, M, B, V> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: Copy, E, N, T, U, M, B, V> Copy for TaggedPlace<'_, R, E, N, T, U, M, B, V> {}

impl<R: Copy, E, N, T, U, M, B, V> CppDefault for TaggedPlace<'_, R, E, N, T, U, M, B, V> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = {
    type P = TaggedPlace<'static, u8, u8, u8, u8, u8, u8, u8, u8>;
    assert!(size_of::<P>() == crate::host_layout(48, 56) && align_of::<P>() == 8);
    assert!(offset_of!(P, root) == 0);
    assert!(offset_of!(P, flags) == 1);
    assert!(offset_of!(P, selected_union_path) == 2);
    assert!(offset_of!(P, tags) == 3);
    assert!(offset_of!(P, object) == 4);
    assert!(offset_of!(P, generation) == 8);
    assert!(offset_of!(P, variant_offset) == 12);
    assert!(offset_of!(P, entity) == 16);
    assert!(offset_of!(P, offset) == 24);
    assert!(offset_of!(P, r#type) == 32);
    assert!(offset_of!(P, bit_field) == crate::host_layout(36, 40));
    assert!(offset_of!(P, variant) == crate::host_layout(40, 48));
};

impl<'id, R: Copy, E, N, T, U, M, B, V> TaggedPlace<'id, R, E, N, T, U, M, B, V> {
    #[inline(always)]
    pub const fn zero() -> Self
    where
        R: Zeroed,
    {
        const {
            assert!(size_of::<R>() == 1 && align_of::<R>() == 1);
            assert!(size_of::<Self>() == crate::host_layout(48, 56) && align_of::<Self>() == 8);
        }
        Self {
            root: R::ZEROED,
            flags: 0,
            selected_union_path: false,
            tags: 0,
            object: 0,
            generation: 0,
            variant_offset: 0,
            entity: ptr::null(),
            offset: 0,
            r#type: ptr::null(),
            bit_field: ptr::null(),
            variant: ptr::null(),
            _brand: PhantomData,
        }
    }

    #[inline(always)]
    pub fn entity(&self) -> ConstEntityRef<'id, E, N, T, V> {
        let tag = self.tags & PLACE_ENTITY_MASK;
        // SAFETY: `self.tags & PLACE_ENTITY_MASK` and `self.entity` are always
        // updated together by `set_entity` (or zero-initialized to `ENTITY_NONE`).
        unsafe { ConstEntityRef::decode(tag, self.entity) }
    }

    #[inline(always)]
    pub fn set_entity(&mut self, entity: ConstEntityRef<'id, E, N, T, V>) {
        let (tag, ptr) = entity.encode();
        self.tags = (self.tags & !PLACE_ENTITY_MASK) | tag;
        self.entity = ptr;
    }

    #[inline(always)]
    pub fn entity_addr(&self) -> usize {
        self.entity.addr()
    }

    #[inline(always)]
    pub fn r#type(&self) -> Option<&'id T> {
        // SAFETY: `self.r#type` is null or came from `set_type(Some(&'id T))`.
        unsafe { self.r#type.as_ref() }
    }

    #[inline(always)]
    pub fn set_type(&mut self, ty: Option<&'id T>) {
        self.r#type = ty.map_or(ptr::null(), ptr::from_ref);
    }

    #[inline(always)]
    pub fn type_addr(&self) -> usize {
        self.r#type.addr()
    }

    #[inline(always)]
    pub fn bit_field(&self) -> Option<&'id B> {
        // SAFETY: `self.bit_field` is null or came from `set_bit_field(Some(&'id B))`.
        unsafe { self.bit_field.as_ref() }
    }

    #[inline(always)]
    pub fn set_bit_field(&mut self, bit_field: Option<&'id B>) {
        self.bit_field = bit_field.map_or(ptr::null(), ptr::from_ref);
    }

    #[inline(always)]
    pub fn variant(&self) -> ConstVariantRef<'id, M, U> {
        match self.tags >> PLACE_VARIANT_SHIFT {
            VARIANT_NONE => ConstVariantRef::None,
            // SAFETY: `VARIANT_MEMBER` stores a non-null `&'id M` in `self.variant`.
            VARIANT_MEMBER => ConstVariantRef::Member(unsafe { &*self.variant.cast::<M>() }),
            // SAFETY: `VARIANT_SELECTION` stores a non-null `&'id U` in `self.variant`.
            VARIANT_SELECTION => ConstVariantRef::Selection(unsafe { &*self.variant.cast::<U>() }),
            _ => unreachable!("invalid TaggedPlace variant tag"),
        }
    }

    #[inline(always)]
    pub fn set_variant(&mut self, variant: ConstVariantRef<'id, M, U>) {
        let (vtag, ptr) = match variant {
            ConstVariantRef::None => (VARIANT_NONE, ptr::null()),
            ConstVariantRef::Member(m) => (VARIANT_MEMBER, ptr::from_ref(m).cast()),
            ConstVariantRef::Selection(u) => (VARIANT_SELECTION, ptr::from_ref(u).cast()),
        };
        self.tags = (self.tags & PLACE_ENTITY_MASK) | (vtag << PLACE_VARIANT_SHIFT);
        self.variant = ptr;
    }

    #[inline(always)]
    pub fn variant_addr(&self) -> usize {
        self.variant.addr()
    }
}

impl<'id, K: Copy + Zeroed, R: Copy + Zeroed, F: Copy, E, N, T, U, M, B, C>
    TaggedPlace<'id, R, E, N, T, U, M, B, TaggedConstStored<K, R, F, E, N, T, U, C>>
{
    /// Converts this place into a pointer [`TaggedConstDraft`], transferring
    /// `root`, `flags`, `object`, `generation`, `entity`, `offset`, and any
    /// selected union-path variant with strict provenance.
    #[inline(always)]
    pub fn to_pointer_value(
        &self,
        kind: K,
        ptr_type: Option<&'id T>,
    ) -> TaggedConstDraft<'id, K, R, F, E, N, T, U, C> {
        let mut value = TaggedConstDraft::zero();
        value.kind = kind;
        value.root = self.root;
        value.flags = self.flags;
        value.set_count_extra(self.object, self.generation);
        value.set_type(ptr_type);
        if self.selected_union_path {
            value.set_high_variant(self.variant().as_selection());
        }
        value.set_address(self.entity(), self.offset);
        value
    }

    /// Inverse of [`Self::to_pointer_value`]: constructs a [`TaggedPlace`] from
    /// a pointer [`TaggedConstDraft`], masking `flags` with `flags_mask`.
    #[inline(always)]
    pub fn from_pointer_value(
        pointer: &TaggedConstDraft<'id, K, R, F, E, N, T, U, C>,
        flags_mask: u8,
        designated: Option<&'id T>,
    ) -> Self {
        let mut place = Self::zero();
        place.root = pointer.root;
        place.flags = pointer.flags & flags_mask;
        place.object = pointer.count();
        place.generation = pointer.extra();
        place.set_entity(pointer.address_entity());
        place.offset = pointer.address_offset();
        place.set_type(designated);
        if let Some(sel) = pointer.high_variant() {
            place.set_variant(ConstVariantRef::Selection(sel));
            place.selected_union_path = true;
        }
        place
    }
}

#[cold]
#[inline(never)]
fn tagged_const_published_count() -> ! {
    panic!("cannot overwrite published slice length directly")
}

#[cold]
#[inline(never)]
fn tagged_const_invalid() -> ! {
    panic!("invalid TaggedConst payload access")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena_h::MonotonicArenaStorage;
    use crate::derived::Derived;
    use crate::rewind_pool::{PoolKind, RewindPool};
    use std::cell::Cell;

    #[repr(transparent)]
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct KindTag(u8);
    impl Zeroed for KindTag {
        const ZEROED: Self = Self(0);
    }

    #[repr(transparent)]
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct RootTag(u8);
    impl Zeroed for RootTag {
        const ZEROED: Self = Self(0);
    }

    /// Mimics x87 `ConstFloating { value: LongDouble }` with 10 initialized
    /// bytes and 6 padding bytes at align 16.
    #[repr(C, align(16))]
    #[derive(Clone, Copy)]
    struct Float10 {
        bytes: [u8; 10],
    }

    #[repr(C)]
    struct FakeEntity {
        id: u32,
        mut_cell: Cell<u32>,
    }

    #[repr(C)]
    struct FakeDerivedEntity {
        base: FakeEntity,
        extra: u64,
    }

    // SAFETY: `FakeDerivedEntity` is `#[repr(C)]` with `base: FakeEntity` at
    // offset 0; `id == 11` uniquely marks `FakeDerivedEntity` in this test.
    unsafe impl Derived for FakeDerivedEntity {
        type Base = FakeEntity;
        fn matches(base: &FakeEntity) -> bool {
            base.id == 11
        }
    }

    struct FakeExpr {
        tag: u32,
    }

    struct FakeType {
        code: u32,
    }

    struct FakeUnionSel {
        ordinal: u32,
    }

    struct FakeMember {
        offset: u32,
    }

    struct FakeBitField {
        width: u32,
    }

    struct FakeCArray {
        len: u32,
    }

    /// Direct type aliases (zero newtype, zero unsafe impl outside `cppgm-memory`).
    type StoredVal = TaggedConstStored<
        KindTag,
        RootTag,
        Float10,
        FakeEntity,
        FakeExpr,
        FakeType,
        FakeUnionSel,
        FakeCArray,
    >;

    type DraftVal<'id> = TaggedConstDraft<
        'id,
        KindTag,
        RootTag,
        Float10,
        FakeEntity,
        FakeExpr,
        FakeType,
        FakeUnionSel,
        FakeCArray,
    >;

    type Place<'id> = TaggedPlace<
        'id,
        RootTag,
        FakeEntity,
        FakeExpr,
        FakeType,
        FakeUnionSel,
        FakeMember,
        FakeBitField,
        StoredVal,
    >;

    #[test]
    fn tagged_const_all_arms_and_provenance_pass_miri() {
        assert_eq!(size_of::<DraftVal<'static>>(), 48);
        assert_eq!(align_of::<DraftVal<'static>>(), 16);
        assert_eq!(size_of::<StoredVal>(), 48);
        assert_eq!(align_of::<StoredVal>(), 16);
        assert_eq!(size_of::<Place<'static>>(), 56);
        assert_eq!(align_of::<Place<'static>>(), 8);

        let mut store = MonotonicArenaStorage::new();
        let arena = store.monotonic();
        let derived_ent = arena
            .alloc_node(FakeDerivedEntity {
                base: FakeEntity {
                    id: 11,
                    mut_cell: Cell::new(3),
                },
                extra: 0xABCD_1234,
            })
            .unwrap();
        let ent = derived_ent.as_graph_ref().upcast();
        let expr_node = arena.alloc_node(FakeExpr { tag: 22 }).unwrap();
        // SAFETY: `expr_node` lives in the monotonic `'id` arena.
        let expr = unsafe { Node::from_ptr(expr_node.as_ptr()) };
        let ty1 = arena.alloc_node(FakeType { code: 33 }).unwrap();
        let ty2 = arena.alloc_node(FakeType { code: 44 }).unwrap();
        let sel = arena.alloc_node(FakeUnionSel { ordinal: 5 }).unwrap();
        let mem = arena.alloc_node(FakeMember { offset: 8 }).unwrap();
        let bf = arena.alloc_node(FakeBitField { width: 7 }).unwrap();
        let carr = arena.alloc_node(FakeCArray { len: 12 }).unwrap();

        // 1. Zero / Bits / HighBits / NullMemberPointer behavior.
        let mut v = DraftVal::zero();
        assert_eq!(v.kind, KindTag(0));
        assert_eq!(v.root, RootTag(0));
        assert_eq!(v.bits(), 0);
        assert_eq!(v.high_bits(), 0);
        assert!(v.address_entity().is_none());
        assert_eq!(v.address_entity_addr(), 0);
        assert_eq!(v.address_offset(), 0);
        v.set_type(Some(ty1.as_ref()));
        assert_eq!(v.r#type().unwrap().code, 33);
        v.set_bits(0xDEAD_BEEF_CAFE_BABEu64);
        v.set_high_bits(0x1122_3344_5566_7788u64);
        assert_eq!(v.bits(), 0xDEAD_BEEF_CAFE_BABEu64);
        assert_eq!(v.high_bits(), 0x1122_3344_5566_7788u64);

        // Transitioning zeroed bits to address via `set_address_offset`.
        let mut abs = DraftVal::zero();
        abs.set_address_offset(0x4000);
        assert!(abs.address_entity().is_none());
        assert_eq!(abs.address_offset(), 0x4000);

        // 2. Floating with partial padding bytes, copied by value and stored in arena.
        let mut vf = DraftVal::zero();
        vf.set_floating(Float10 {
            bytes: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        });
        let vf_copy = vf;
        assert_eq!(vf_copy.floating().bytes, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let vf_stored = arena.alloc_erased(vf_copy).unwrap();
        assert_eq!(vf_stored.floating().bytes, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

        // 3. ErasedReferent unaligned strict-provenance roundtrip + GraphRef downcast + EraseInArena.
        let mut vp = DraftVal::zero();
        vp.kind = KindTag(5);
        vp.root = RootTag(1);
        vp.set_type(Some(ty1.as_ref()));
        vp.set_address(ConstEntityRef::Entity(ent), 16);
        vp.set_erased_referent(Some(ty2.as_ref()));
        vp.set_high_variant(Some(sel.as_ref()));
        let vp_copy = vp;
        assert_eq!(vp_copy.erased_referent().unwrap().code, 44);
        assert_eq!(vp_copy.high_variant().unwrap().ordinal, 5);
        assert_eq!(vp_copy.count(), 0);
        assert_eq!(vp_copy.extra(), 0);
        let recovered_ent = vp_copy.address_entity().as_entity().unwrap();
        assert_eq!(recovered_ent.id, 11);
        assert_eq!(
            recovered_ent.downcast::<FakeDerivedEntity>().unwrap().extra,
            0xABCD_1234
        );
        assert_eq!(vp_copy.address_offset(), 16);
        let vp_stored = arena.alloc_erased(vp_copy).unwrap();
        assert_eq!(vp_stored.kind(), KindTag(5));
        assert_eq!(vp_stored.root(), RootTag(1));
        assert_eq!(vp_stored.erased_referent().unwrap().code, 44);
        assert_eq!(vp_stored.high_variant().unwrap().ordinal, 5);
        assert_eq!(
            vp_stored
                .address_entity()
                .as_entity()
                .unwrap()
                .downcast::<FakeDerivedEntity>()
                .unwrap()
                .extra,
            0xABCD_1234
        );
        assert_eq!(vp_stored.to_draft().erased_referent().unwrap().code, 44);

        // 4. CArray & PoolElements + set_pool_count + union extra preservation.
        let mut vc = DraftVal::zero();
        vc.set_c_array(Some(carr.as_ref()));
        assert_eq!(vc.c_array().unwrap().len, 12);

        let mut pool = RewindPool::new(PoolKind::Scratch);
        let elem_addr = pool.alloc_slice_fill(4, vp_copy).unwrap();
        let mut va = DraftVal::zero();
        va.set_extra(3);
        va.set_pool_elements(elem_addr, 4);
        assert_eq!(va.pool_elements(), Some((elem_addr, 4)));
        assert_eq!(va.extra(), 3);
        va.set_pool_count(2);
        assert_eq!(va.pool_elements(), Some((elem_addr, 2)));
        assert_eq!(va.extra(), 3);

        // 5. TaggedPlace all entity/variant arms + to_pointer_value / from_pointer_value.
        let mut pl = Place::zero();
        pl.root = RootTag(2);
        pl.flags = 0x5;
        pl.object = 9;
        pl.generation = 17;
        pl.variant_offset = 4;
        pl.offset = -8;
        pl.set_type(Some(ty1.as_ref()));
        pl.set_bit_field(Some(bf.as_ref()));
        pl.set_entity(ConstEntityRef::Expr(expr));
        pl.set_variant(ConstVariantRef::Member(mem.as_ref()));
        assert_eq!(pl.entity().as_expr().unwrap().tag, 22);
        assert_eq!(pl.variant().as_member().unwrap().offset, 8);
        assert_eq!(pl.bit_field().unwrap().width, 7);

        pl.set_variant(ConstVariantRef::Selection(sel.as_ref()));
        pl.selected_union_path = true;
        let ptr_val: DraftVal<'_> = pl.to_pointer_value(KindTag(5), Some(ty2.as_ref()));
        assert_eq!(ptr_val.kind, KindTag(5));
        assert_eq!(ptr_val.root, RootTag(2));
        assert_eq!(ptr_val.flags, 0x5);
        assert_eq!(ptr_val.count(), 9);
        assert_eq!(ptr_val.extra(), 17);
        assert_eq!(ptr_val.r#type().unwrap().code, 44);
        assert_eq!(ptr_val.address_entity().as_expr().unwrap().tag, 22);
        assert_eq!(ptr_val.address_offset(), -8);
        assert_eq!(ptr_val.high_variant().unwrap().ordinal, 5);

        let pl2 = Place::from_pointer_value(&ptr_val, 0x5, Some(ty1.as_ref()));
        assert_eq!(pl2.root, RootTag(2));
        assert_eq!(pl2.object, 9);
        assert_eq!(pl2.generation, 17);
        assert!(pl2.selected_union_path);
        assert_eq!(pl2.variant().as_selection().unwrap().ordinal, 5);
        assert_eq!(pl2.entity().as_expr().unwrap().tag, 22);
        assert_eq!(pl2.offset, -8);

        // 6. Self-referential temporary rebase + union extra preserved across set_published_elements.
        let root_node = arena
            .try_alloc_erased_with_self::<DraftVal<'_>, crate::BadAlloc>(|root_slot| {
                let children =
                    arena.try_alloc_erased_slice_with::<DraftVal<'_>, crate::BadAlloc>(2, |i| {
                        let mut child = DraftVal::zero();
                        if i == 0 {
                            child.kind = KindTag(2);
                            child.set_bits(777);
                        } else {
                            child.kind = KindTag(5);
                            child.root = RootTag(5);
                            child.set_address_offset(40);
                            child.set_address_self_slot(root_slot);
                        }
                        Ok(child)
                    })?;
                let mut root = DraftVal::zero();
                root.kind = KindTag(8);
                root.set_extra(2);
                root.set_published_elements(children);
                Ok(root)
            })
            .unwrap();

        assert_eq!(root_node.extra(), 2);
        let elems = root_node.published_elements().unwrap();
        assert_eq!(elems.len(), 2);
        assert_eq!(elems[0].bits(), 777);
        assert_eq!(elems[1].address_offset(), 40);
        let self_ref = elems[1].address_entity().as_temp().unwrap();
        assert!(ptr::eq(self_ref, root_node.as_ref()));
        assert_eq!(self_ref.published_elements().unwrap()[0].bits(), 777);

        // Also test Type entity arm.
        let mut tptr = DraftVal::zero();
        tptr.set_address(ConstEntityRef::Type(ty1.as_ref()), 0);
        assert_eq!(tptr.address_entity().as_type().unwrap().code, 33);
        assert_eq!(
            tptr.address_entity().raw_addr(),
            ptr::from_ref(ty1.as_ref()).addr()
        );
        derived_ent.as_ref().base.mut_cell.set(9);
        assert_eq!(derived_ent.as_ref().base.mut_cell.get(), 9);
    }

    #[test]
    #[should_panic(expected = "cannot overwrite published slice length directly")]
    fn set_count_on_published_elements_panics() {
        let mut store = MonotonicArenaStorage::new();
        let arena = store.monotonic();
        let elems = arena.copy_erased_slice(&[DraftVal::zero()]).unwrap();
        let mut v = DraftVal::zero();
        v.set_published_elements(elems);
        v.set_count(99);
    }
}
