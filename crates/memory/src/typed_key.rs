//! Strict-provenance length-prefixed typed keys for arena-backed placeholder
//! and decltype tables.
//!
//! Replaces raw `u64` pointer-punning in `TemplateParameterEntity::key` while
//! keeping [`LengthPrefixedTypedKeyLink`] and [`TypedKeyPrefixed`] at exactly
//! 8 bytes (matching the C++ pointer member layout).
//!
//! Arena layout (8-byte aligned):
//! - Word `0`: `len: u64` (`len <= u32::MAX`)
//! - Words `1..=len`: `[WordPayload; len]`, each 8 bytes holding either a `u64`
//!   word or a `*const ()` pointer with intact provenance
//! - Tail bytes at byte offset `8 * (1 + len)`: `[u8; (len + 3) / 4]` storing
//!   2-bit tags per word (`0 = Word`, `1 = P0`, `2 = P1`, `3 = P2`).

use super::arena_h::{KeySlice, MonotonicArena};
use super::bad_alloc::BadAlloc;
use super::cpp_default::CppDefault;
use super::derived::GraphRef;
use super::flat_map_h::{FlatMap, FlatMapEquiv, FlatMapHash};
use super::map_slots::FnvU64SliceHash;
use super::storage_slot::StorageSlot;
use super::zeroed::Zeroed;
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::{MaybeUninit, align_of, size_of};
use std::ptr::{self, NonNull};

const TAG_WORD: u8 = 0;
const TAG_P0: u8 = 1;
const TAG_P1: u8 = 2;
const TAG_P2: u8 = 3;

#[cold]
#[inline(never)]
fn typed_key_bitor_on_pointer() -> ! {
    panic!("bitor_at requires TypedKeyWord::Word")
}

/// One typed entry in a length-prefixed key: a plain 64-bit word, an optional
/// shared reference (`P0`, `P2`), or an optional whole-record [`GraphRef`]
/// handle (`P1`, preserving full derived-record provenance for safe downcasts),
/// without pointer-to-integer round-trips.
pub enum TypedKeyWord<'a, P0, P1, P2> {
    Word(u64),
    P0(Option<&'a P0>),
    P1(Option<GraphRef<'a, P1>>),
    P2(Option<&'a P2>),
}

impl<P0, P1, P2> Clone for TypedKeyWord<'_, P0, P1, P2> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<P0, P1, P2> Copy for TypedKeyWord<'_, P0, P1, P2> {}

impl<P0, P1, P2> std::fmt::Debug for TypedKeyWord<'_, P0, P1, P2> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Word(w) => write!(f, "Word({w:#x})"),
            Self::P0(p) => write!(f, "P0({:#x})", p.map_or(0, |r| ptr::from_ref(r).addr())),
            Self::P1(p) => write!(f, "P1({:#x})", p.map_or(0, |r| r.as_ptr().addr())),
            Self::P2(p) => write!(f, "P2({:#x})", p.map_or(0, |r| ptr::from_ref(r).addr())),
        }
    }
}

impl<'a, P0, P1, P2> TypedKeyWord<'a, P0, P1, P2> {
    /// Extract the 64-bit numeric word value (or pointer address / 0 for null)
    /// via strict provenance `.addr()`, matching C++ `u64` key words.
    #[inline(always)]
    pub fn bits(self) -> u64 {
        match self {
            Self::Word(w) => w,
            Self::P0(p) => p.map_or(0, |r| ptr::from_ref(r).addr() as u64),
            Self::P1(p) => p.map_or(0, |r| r.as_ptr().addr() as u64),
            Self::P2(p) => p.map_or(0, |r| ptr::from_ref(r).addr() as u64),
        }
    }

    #[inline(always)]
    pub fn as_p0(self) -> Option<&'a P0> {
        match self {
            Self::P0(p) => p,
            _ => None,
        }
    }

    #[inline(always)]
    pub fn as_p1(self) -> Option<GraphRef<'a, P1>> {
        match self {
            Self::P1(p) => p,
            _ => None,
        }
    }

    #[inline(always)]
    pub fn as_p2(self) -> Option<&'a P2> {
        match self {
            Self::P2(p) => p,
            _ => None,
        }
    }
}

impl<'a, 'b, P0, P1, P2> PartialEq<TypedKeyWord<'b, P0, P1, P2>> for TypedKeyWord<'a, P0, P1, P2> {
    #[inline(always)]
    fn eq(&self, other: &TypedKeyWord<'b, P0, P1, P2>) -> bool {
        self.bits() == other.bits()
    }
}

impl<P0, P1, P2> Eq for TypedKeyWord<'_, P0, P1, P2> {}

#[repr(C)]
#[derive(Clone, Copy)]
union WordPayload {
    word: u64,
    ptr: *const (),
}

const _: () = assert!(size_of::<WordPayload>() == 8 && align_of::<WordPayload>() == 8);

/// 8-byte `Copy` handle to an immutable arena-allocated length-prefixed typed
/// key (`[len: u64, payloads: [WordPayload; len], tags: [u8; (len + 3) / 4]]`).
#[repr(transparent)]
pub struct TypedKeyPrefixed<'a, P0, P1, P2> {
    ptr: NonNull<u64>,
    _marker: PhantomData<&'a (P0, P1, P2)>,
}

impl<P0, P1, P2> Clone for TypedKeyPrefixed<'_, P0, P1, P2> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<P0, P1, P2> Copy for TypedKeyPrefixed<'_, P0, P1, P2> {}

impl<P0, P1, P2> std::fmt::Debug for TypedKeyPrefixed<'_, P0, P1, P2> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TypedKeyPrefixed({:p}, len={})", self.ptr, self.len())
    }
}

impl<P0, P1, P2> CppDefault for TypedKeyPrefixed<'_, P0, P1, P2> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

impl<'a, P0, P1, P2> TypedKeyPrefixed<'a, P0, P1, P2> {
    /// Wrap a raw pointer to an arena-allocated length-prefixed typed key.
    ///
    /// # Safety
    /// `ptr` is non-null, 8-byte aligned, retains provenance over the entire
    /// `8 * (1 + len) + (len + 3) / 4` byte allocation (`len <= u32::MAX`),
    /// and points to an initialized immutable typed-key record whose pointee
    /// references all stay valid and unchanged for `'a`.
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *const ()) -> Self {
        Self {
            // SAFETY: caller guarantees `ptr` is non-null.
            ptr: unsafe { NonNull::new_unchecked(ptr.cast::<u64>().cast_mut()) },
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn as_ptr(self) -> *const () {
        self.ptr.as_ptr().cast::<()>().cast_const()
    }

    #[inline(always)]
    pub fn ptr_eq(self, other: Self) -> bool {
        self.ptr == other.ptr
    }

    #[inline(always)]
    pub fn len(self) -> usize {
        // SAFETY: `self.ptr` points to the live initialized `len: u64` header
        // word for `'a`.
        unsafe { self.ptr.as_ptr().read() as usize }
    }

    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Read the 2-bit tag for `index` without bounds checking.
    ///
    /// # Safety
    /// `index < len` where `len == self.len()`.
    #[inline(always)]
    unsafe fn word_tag_unchecked(self, index: usize, len: usize) -> u8 {
        let base = self.ptr.as_ptr().cast::<u8>();
        let tag_offset = (len + 1) * size_of::<u64>() + (index >> 2);
        // SAFETY: `index < len` places `tag_offset` inside the initialized tail
        // tag bytes of this allocation, and `self.ptr` carries full allocation
        // provenance.
        let byte = unsafe { base.add(tag_offset).read() };
        (byte >> ((index & 3) * 2)) & 0b11
    }

    /// Return a pointer to `WordPayload` for `index` without bounds checking.
    ///
    /// # Safety
    /// `index < self.len()`.
    #[inline(always)]
    unsafe fn payload_ptr_unchecked(self, index: usize) -> *const WordPayload {
        // SAFETY: `index < self.len()` places `1 + index` inside the payload
        // words of this live allocation.
        unsafe { self.ptr.as_ptr().add(1 + index).cast::<WordPayload>() }
    }

    /// Read the `u64` bit representation of word `index` by reading ONLY the
    /// active union field selected by its 2-bit tag.
    ///
    /// # Safety
    /// `index < len` where `len == self.len()`.
    #[inline(always)]
    unsafe fn word_bits_unchecked(self, index: usize, len: usize) -> u64 {
        // SAFETY: caller guarantees `index < len == self.len()`.
        let tag = unsafe { self.word_tag_unchecked(index, len) };
        // SAFETY: caller guarantees `index < len == self.len()`.
        let payload = unsafe { self.payload_ptr_unchecked(index) };
        if tag == TAG_WORD {
            // SAFETY: `tag == TAG_WORD` certifies `payload.word` is active.
            unsafe { ptr::addr_of!((*payload).word).read() }
        } else {
            // SAFETY: `tag != TAG_WORD` certifies `payload.ptr` is active.
            unsafe { ptr::addr_of!((*payload).ptr).read().addr() as u64 }
        }
    }

    /// Return the typed word at `index`, or `None` if `index >= self.len()`.
    #[inline(always)]
    pub fn get(self, index: usize) -> Option<TypedKeyWord<'a, P0, P1, P2>> {
        let len = self.len();
        if index >= len {
            return None;
        }
        // SAFETY: `index < len == self.len()`.
        let tag = unsafe { self.word_tag_unchecked(index, len) };
        // SAFETY: `index < len == self.len()`.
        let payload = unsafe { self.payload_ptr_unchecked(index) };
        Some(match tag {
            TAG_WORD => {
                // SAFETY: `tag == TAG_WORD` certifies `payload.word` is active.
                TypedKeyWord::Word(unsafe { ptr::addr_of!((*payload).word).read() })
            }
            TAG_P0 => {
                // SAFETY: `tag == TAG_P0` certifies `payload.ptr` is active and
                // holds null or a valid `&'a P0` pointer with intact provenance.
                let p = unsafe { ptr::addr_of!((*payload).ptr).read() }.cast::<P0>();
                // SAFETY: `p` is null or points to a live immutable `P0` for `'a`.
                TypedKeyWord::P0(unsafe { p.as_ref() })
            }
            TAG_P1 => {
                // SAFETY: `tag == TAG_P1` certifies `payload.ptr` is active and
                // holds null or a valid whole-record `GraphRef<'a, P1>` pointer
                // with intact provenance.
                let p = unsafe { ptr::addr_of!((*payload).ptr).read() }.cast::<P1>();
                // SAFETY: `p` is null or meets `GraphRef::from_nullable`'s
                // invariant for `'a` (originally stored from a `GraphRef`).
                TypedKeyWord::P1(unsafe { GraphRef::from_nullable(p) })
            }
            _ => {
                // SAFETY: `tag == TAG_P2` (only remaining 2-bit tag) certifies
                // `payload.ptr` is active and holds null or a valid `&'a P2`
                // pointer with intact provenance.
                let p = unsafe { ptr::addr_of!((*payload).ptr).read() }.cast::<P2>();
                // SAFETY: `p` is null or points to a live immutable `P2` for `'a`.
                TypedKeyWord::P2(unsafe { p.as_ref() })
            }
        })
    }

    /// Return the typed word at `index`, panicking via `index_out_of_bounds` if
    /// out of range.
    #[inline(always)]
    pub fn at(self, index: usize) -> TypedKeyWord<'a, P0, P1, P2> {
        match self.get(index) {
            Some(word) => word,
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Return the `u64` bits of the word at `index`, panicking via
    /// `index_out_of_bounds` if out of range.
    #[inline(always)]
    pub fn word_bits(self, index: usize) -> u64 {
        self.at(index).bits()
    }

    /// Exact FNV-style 64-bit hash over `start..self.len()`, matching
    /// `map_slots::fnv_u64_slice_hash(&words[start..])` bit-for-bit.
    /// Panics via `index_out_of_bounds` if `start > self.len()`.
    #[inline(always)]
    pub fn fnv_hash_from(self, start: usize) -> u64 {
        let len = self.len();
        if start > len {
            crate::node::index_out_of_bounds();
        }
        let mut hash = (len - start) as u64;
        for i in start..len {
            // SAFETY: `start <= i < len == self.len()`.
            let bits = unsafe { self.word_bits_unchecked(i, len) };
            hash = (hash ^ bits).wrapping_mul(0x100000001B3);
        }
        hash
    }

    /// Exact FNV-style 64-bit hash over `0..self.len()`, matching
    /// `map_slots::fnv_u64_slice_hash` bit-for-bit.
    #[inline(always)]
    pub fn fnv_hash(self) -> u64 {
        self.fnv_hash_from(0)
    }

    /// Compare `self[start..]` and `other[start..]` for exact length and
    /// word-bit equality. Panics via `index_out_of_bounds` if `start` exceeds
    /// either key's length.
    #[inline(always)]
    pub fn tail_eq<'b>(self, other: TypedKeyPrefixed<'b, P0, P1, P2>, start: usize) -> bool {
        let len = self.len();
        let other_len = other.len();
        if start > len || start > other_len {
            crate::node::index_out_of_bounds();
        }
        if len != other_len {
            return false;
        }
        if self.ptr == other.ptr {
            return true;
        }
        for i in start..len {
            // SAFETY: `start <= i < len == self.len() == other.len()`.
            let a = unsafe { self.word_bits_unchecked(i, len) };
            // SAFETY: `start <= i < len == self.len() == other.len()`.
            let b = unsafe { other.word_bits_unchecked(i, len) };
            if a != b {
                return false;
            }
        }
        true
    }

    /// Compare this arena key's word bits against a borrowed slice of
    /// [`TypedKeyWord`]s.
    #[inline(always)]
    pub fn equals_words(self, words: &[TypedKeyWord<'_, P0, P1, P2>]) -> bool {
        let len = self.len();
        if len != words.len() {
            return false;
        }
        for (i, &word) in words.iter().enumerate() {
            // SAFETY: `i < len == words.len() == self.len()`.
            if unsafe { self.word_bits_unchecked(i, len) } != word.bits() {
                return false;
            }
        }
        true
    }
}

impl<'a, 'b, P0, P1, P2> PartialEq<TypedKeyPrefixed<'b, P0, P1, P2>>
    for TypedKeyPrefixed<'a, P0, P1, P2>
{
    #[inline(always)]
    fn eq(&self, other: &TypedKeyPrefixed<'b, P0, P1, P2>) -> bool {
        if self.ptr == other.ptr {
            return true;
        }
        let len = self.len();
        if len != other.len() {
            return false;
        }
        for i in 0..len {
            // SAFETY: `i < len == self.len() == other.len()`.
            let a = unsafe { self.word_bits_unchecked(i, len) };
            // SAFETY: `i < len == self.len() == other.len()`.
            let b = unsafe { other.word_bits_unchecked(i, len) };
            if a != b {
                return false;
            }
        }
        true
    }
}

impl<P0, P1, P2> Eq for TypedKeyPrefixed<'_, P0, P1, P2> {}

/// 8-byte nullable arena link (`Cell<*const ()>`) to a length-prefixed typed
/// key (exact C++ `TemplateParameterEntity::key` size and alignment: 8 bytes,
/// align 8).
///
/// Neither `Copy` nor `Clone`: non-null targets can only be installed through
/// [`crate::arena_h::ArenaNode::set_typed_key_prefixed`],
/// [`crate::arena_h::InArena::set_typed_key_prefixed`],
/// [`crate::node::DraftVal::set_typed_key_prefixed`], or `unsafe`
/// [`Self::set_raw`], tying every returned [`TypedKeyPrefixed<'_, P0, P1, P2>`]
/// to the stationary holder's lifetime.
///
/// Invariant in `P0`, `P1` and `P2`: those setters store through a shared
/// projection to this field, so a covariant parameter would let the
/// projection name the field at a supertype and store a key the declared
/// type reads back too long.
///
/// ```compile_fail,E0597
/// use urc_memory::arena_h::MonotonicArenaStorage;
/// use urc_memory::node::DraftVal;
/// use urc_memory::typed_key::{LengthPrefixedTypedKeyLink, TypedKeyWord};
/// struct Rec {
///     key: LengthPrefixedTypedKeyLink<&'static u64, (), ()>,
/// }
/// let leaked: &'static u64;
/// {
///     let b = Box::new(0xdead_u64);
///     let r: &u64 = &b;
///     let mut storage = MonotonicArenaStorage::new();
///     let arena = storage.monotonic();
///     let key = arena
///         .alloc_typed_key_prefixed::<&u64, (), ()>(&[TypedKeyWord::P0(Some(&r))])
///         .unwrap();
///     let mut d = DraftVal::new(Rec { key: LengthPrefixedTypedKeyLink::null() });
///     d.set_typed_key_prefixed(|rec| &rec.key, Some(key));
///     leaked = *d.key.get().unwrap().at(0).as_p0().unwrap();
/// }
/// println!("{leaked}");
/// ```
#[repr(transparent)]
pub struct LengthPrefixedTypedKeyLink<P0, P1, P2> {
    ptr: Cell<*const ()>,
    _marker: PhantomData<*mut (P0, P1, P2)>,
}

impl<P0, P1, P2> LengthPrefixedTypedKeyLink<P0, P1, P2> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self {
            ptr: Cell::new(ptr::null()),
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.ptr.get().is_null()
    }

    #[inline(always)]
    pub fn clear(&self) {
        self.ptr.set(ptr::null());
    }

    #[inline(always)]
    pub fn as_ptr(&self) -> *const () {
        self.ptr.get()
    }

    #[inline(always)]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.ptr.get() == other.ptr.get()
    }

    /// Borrow the target as a covariant [`TypedKeyPrefixed<'_, P0, P1, P2>`]
    /// bound to `&self`, or `None` when null.
    #[inline(always)]
    pub fn get(&self) -> Option<TypedKeyPrefixed<'_, P0, P1, P2>> {
        let ptr = self.ptr.get();
        if ptr.is_null() {
            None
        } else {
            // SAFETY: every non-null pointer stored via `set_raw` or
            // monotonic-arena publishers addresses a live immutable
            // `TypedKeyPrefixed` allocation (`len <= u32::MAX`) whose pointees
            // all outlive `&self`.
            Some(unsafe { TypedKeyPrefixed::from_ptr(ptr) })
        }
    }

    /// Install a raw length-prefixed typed-key pointer.
    ///
    /// # Safety
    /// `ptr` is null or addresses a live immutable `TypedKeyPrefixed` arena
    /// allocation (`len <= u32::MAX`, full allocation provenance) whose
    /// storage and pointees stay allocated and unchanged for as long as this
    /// holder or any handle lent from it can be read.
    #[inline(always)]
    pub unsafe fn set_raw(&self, ptr: *const ()) {
        self.ptr.set(ptr);
    }
}

impl<P0, P1, P2> Zeroed for LengthPrefixedTypedKeyLink<P0, P1, P2> {
    const ZEROED: Self = Self::null();
}

impl<P0, P1, P2> CppDefault for LengthPrefixedTypedKeyLink<P0, P1, P2> {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

const _: () = assert!(
    size_of::<LengthPrefixedTypedKeyLink<u8, u16, u32>>() == size_of::<usize>()
        && align_of::<LengthPrefixedTypedKeyLink<u8, u16, u32>>() == size_of::<usize>()
);
const _: () = assert!(
    size_of::<TypedKeyPrefixed<'static, u8, u16, u32>>() == size_of::<usize>()
        && align_of::<TypedKeyPrefixed<'static, u8, u16, u32>>() == size_of::<usize>()
        && size_of::<Option<TypedKeyPrefixed<'static, u8, u16, u32>>>() == size_of::<usize>()
);

#[inline(always)]
pub(crate) fn fnv_typed_key_slice_hash<P0, P1, P2>(words: &[TypedKeyWord<'_, P0, P1, P2>]) -> u64 {
    let mut hash = words.len() as u64;
    for &word in words {
        hash = (hash ^ word.bits()).wrapping_mul(0x100000001B3);
    }
    hash
}

/// FNV-style 64-bit hash for [`TypedKeyPrefixed`] and `&[TypedKeyWord]`,
/// matching [`crate::map_slots::FnvU64SliceHash`] bit-for-bit.
#[derive(Default)]
pub struct FnvTypedKeyHash;

impl<P0, P1, P2> FlatMapHash<TypedKeyPrefixed<'_, P0, P1, P2>> for FnvTypedKeyHash {
    #[inline(always)]
    fn hash(&self, key: &TypedKeyPrefixed<'_, P0, P1, P2>) -> u64 {
        key.fnv_hash()
    }
}

impl<P0, P1, P2> FlatMapHash<[TypedKeyWord<'_, P0, P1, P2>]> for FnvTypedKeyHash {
    #[inline(always)]
    fn hash(&self, key: &[TypedKeyWord<'_, P0, P1, P2>]) -> u64 {
        fnv_typed_key_slice_hash(key)
    }
}

impl<'a, 'b, P0, P1, P2> FlatMapEquiv<[TypedKeyWord<'b, P0, P1, P2>]>
    for TypedKeyPrefixed<'a, P0, P1, P2>
{
    #[inline(always)]
    fn equiv(&self, query: &[TypedKeyWord<'b, P0, P1, P2>]) -> bool {
        self.equals_words(query)
    }
}

impl<'a, 'b, P0, P1, P2> FlatMapEquiv<TypedKeyPrefixed<'b, P0, P1, P2>>
    for TypedKeyPrefixed<'a, P0, P1, P2>
{
    #[inline(always)]
    fn equiv(&self, query: &TypedKeyPrefixed<'b, P0, P1, P2>) -> bool {
        *self == *query
    }
}

impl<P0, P1, P2> FlatMapHash<[TypedKeyWord<'_, P0, P1, P2>]> for FnvU64SliceHash {
    #[inline(always)]
    fn hash(&self, key: &[TypedKeyWord<'_, P0, P1, P2>]) -> u64 {
        fnv_typed_key_slice_hash(key)
    }
}

impl<P0, P1, P2> FlatMapEquiv<[TypedKeyWord<'_, P0, P1, P2>]> for KeySlice<'_, u64> {
    #[inline(always)]
    fn equiv(&self, query: &[TypedKeyWord<'_, P0, P1, P2>]) -> bool {
        let slice = self.as_slice();
        if slice.len() != query.len() {
            return false;
        }
        for (&bits, &word) in slice.iter().zip(query.iter()) {
            if bits != word.bits() {
                return false;
            }
        }
        true
    }
}

impl<'id> MonotonicArena<'id> {
    /// Allocate a length-prefixed typed key (`[len: u64, payloads, tag bytes]`)
    /// directly in this monotonic `'id` arena, preserving strict provenance of
    /// every pointer word.
    #[inline(always)]
    pub fn alloc_typed_key_prefixed<P0: 'id, P1: 'id, P2: 'id>(
        self,
        words: &[TypedKeyWord<'id, P0, P1, P2>],
    ) -> Result<TypedKeyPrefixed<'id, P0, P1, P2>, BadAlloc> {
        let len_u32 = u32::try_from(words.len()).map_err(|_| BadAlloc)?;
        let len = len_u32 as usize;
        let word_count = len.checked_add(1).ok_or(BadAlloc)?;
        let payload_bytes = word_count.checked_mul(size_of::<u64>()).ok_or(BadAlloc)?;
        let tag_bytes = len.div_ceil(4);
        let total_bytes = payload_bytes.checked_add(tag_bytes).ok_or(BadAlloc)?;
        let raw = self
            .as_arena_ref()
            .allocate(total_bytes, align_of::<u64>())?;
        let words_ptr = raw.cast::<u64>();
        // SAFETY: `raw` addresses `total_bytes` fresh 8-byte-aligned bytes in
        // this monotonic `'id` arena, disjoint from `words`. We initialize the
        // length header, all `len` active `WordPayload` fields, and all
        // `tag_bytes` tail tag bytes before publishing `TypedKeyPrefixed`.
        unsafe {
            words_ptr.write(u64::from(len_u32));
            let payloads = words_ptr.add(1).cast::<WordPayload>();
            for (i, &word) in words.iter().enumerate() {
                let payload = match word {
                    TypedKeyWord::Word(w) => WordPayload { word: w },
                    TypedKeyWord::P0(p) => WordPayload {
                        ptr: p.map_or(ptr::null(), |r| ptr::from_ref(r).cast::<()>()),
                    },
                    TypedKeyWord::P1(p) => WordPayload {
                        ptr: p.map_or(ptr::null(), |r| r.as_ptr().cast::<()>().cast_const()),
                    },
                    TypedKeyWord::P2(p) => WordPayload {
                        ptr: p.map_or(ptr::null(), |r| ptr::from_ref(r).cast::<()>()),
                    },
                };
                payloads.add(i).write(payload);
            }
            let tag_base = raw.add(payload_bytes);
            for byte_idx in 0..tag_bytes {
                let mut packed = 0u8;
                let start = byte_idx * 4;
                let end = (start + 4).min(len);
                for (lane, word) in words[start..end].iter().enumerate() {
                    let tag = match *word {
                        TypedKeyWord::Word(_) => TAG_WORD,
                        TypedKeyWord::P0(_) => TAG_P0,
                        TypedKeyWord::P1(_) => TAG_P1,
                        TypedKeyWord::P2(_) => TAG_P2,
                    };
                    packed |= tag << (lane * 2);
                }
                tag_base.add(byte_idx).write(packed);
            }
            Ok(TypedKeyPrefixed::from_ptr(raw.cast::<()>().cast_const()))
        }
    }

    /// Copy an existing [`TypedKeyPrefixed<'id, P0, P1, P2>`] into a fresh
    /// allocation in this monotonic `'id` arena, preserving all word payloads,
    /// pointer provenance, and 2-bit tags.
    #[inline(always)]
    pub fn copy_typed_key_prefixed<P0: 'id, P1: 'id, P2: 'id>(
        self,
        key: TypedKeyPrefixed<'id, P0, P1, P2>,
    ) -> Result<TypedKeyPrefixed<'id, P0, P1, P2>, BadAlloc> {
        let len = key.len();
        let word_count = len.checked_add(1).ok_or(BadAlloc)?;
        let payload_bytes = word_count.checked_mul(size_of::<u64>()).ok_or(BadAlloc)?;
        let tag_bytes = len.div_ceil(4);
        let total_bytes = payload_bytes.checked_add(tag_bytes).ok_or(BadAlloc)?;
        let raw = self
            .as_arena_ref()
            .allocate(total_bytes, align_of::<u64>())?;
        // SAFETY: `key.ptr` addresses `total_bytes` initialized immutable bytes
        // (`len` header, `len` `WordPayload` entries, and `tag_bytes` packed
        // tags) with full allocation provenance; `raw` is a fresh disjoint
        // 8-byte-aligned allocation of `total_bytes` bytes in this monotonic
        // `'id` arena. Byte-wise `copy_nonoverlapping` preserves per-byte
        // pointer provenance for every `P0`/`P1`/`P2` payload word.
        unsafe {
            ptr::copy_nonoverlapping(key.ptr.as_ptr().cast::<u8>(), raw, total_bytes);
            Ok(TypedKeyPrefixed::from_ptr(raw.cast::<()>().cast_const()))
        }
    }
}

impl<'a, P0, P1, P2> StorageSlot<Vec<TypedKeyWord<'a, P0, P1, P2>>> {
    #[inline(never)]
    pub fn push_u64(&self, word: u64) -> Result<(), BadAlloc> {
        self.push(TypedKeyWord::Word(word))
    }

    #[inline(never)]
    pub fn push_p0(&self, p: Option<&'a P0>) -> Result<(), BadAlloc> {
        self.push(TypedKeyWord::P0(p))
    }

    #[inline(never)]
    pub fn push_p1(&self, p: Option<GraphRef<'a, P1>>) -> Result<(), BadAlloc> {
        self.push(TypedKeyWord::P1(p))
    }

    #[inline(never)]
    pub fn push_p2(&self, p: Option<&'a P2>) -> Result<(), BadAlloc> {
        self.push(TypedKeyWord::P2(p))
    }

    #[inline(always)]
    pub fn at_u64(&self, index: usize) -> u64 {
        self.at(index).bits()
    }

    /// Bitwise-OR `bits` into `self[index]` in place. Only valid when
    /// `self[index]` is [`TypedKeyWord::Word`]; panics via a cold stub
    /// otherwise or via `index_out_of_bounds` when out of range.
    #[inline(always)]
    pub fn bitor_at(&self, index: usize, bits: u64) {
        // SAFETY: short exclusive borrow for one in-place update; runs no user
        // code.
        let words = unsafe { &mut *self.raw() };
        match words.get_mut(index) {
            Some(TypedKeyWord::Word(w)) => *w |= bits,
            Some(_) => typed_key_bitor_on_pointer(),
            None => crate::node::index_out_of_bounds(),
        }
    }

    /// Compare `self[base..middle]` and `self[middle..]` for exact length and
    /// word-bit equality without lending any reference out of the slot.
    #[inline(always)]
    pub fn halves_equal(&self, base: usize, middle: usize) -> bool {
        // SAFETY: short shared read running only pure word-bit slice equality.
        let words = unsafe { &*self.raw() };
        if words.len().wrapping_sub(middle) != middle.wrapping_sub(base) {
            return false;
        }
        let Some(left) = words.get(base..middle) else {
            crate::node::index_out_of_bounds()
        };
        let Some(right) = words.get(middle..) else {
            crate::node::index_out_of_bounds()
        };
        left == right
    }

    /// Compute the FNV-style `DecltypeHash` of `&self[base..]` without lending
    /// any reference out of the slot.
    #[inline(always)]
    pub fn fnv_hash_tail(&self, base: usize) -> u64 {
        // SAFETY: short shared read running only pure integer arithmetic.
        let words = unsafe { &*self.raw() };
        let Some(tail) = words.get(base..) else {
            crate::node::index_out_of_bounds()
        };
        fnv_typed_key_slice_hash(tail)
    }

    /// Collect `.bits()` of `&self[base..]` directly into a monotonic `'id`
    /// arena without an intermediate heap allocation (exact `Arena::copy_array`
    /// reservation: 1 word when empty).
    #[inline(always)]
    pub fn copy_u64_tail_to_arena<'id>(
        &self,
        base: usize,
        arena: MonotonicArena<'id>,
    ) -> Result<&'id [u64], BadAlloc> {
        // SAFETY: short shared borrow of `self`; `arena.as_arena_ref().allocate`
        // only calls the monotonic arena allocator and writes plain `u64` bits.
        let words = unsafe { &*self.raw() };
        let Some(tail) = words.get(base..) else {
            crate::node::index_out_of_bounds()
        };
        let count = tail.len();
        let actual = if count == 0 { 1 } else { count };
        let bytes = size_of::<u64>().checked_mul(actual).ok_or(BadAlloc)?;
        let dst = arena
            .as_arena_ref()
            .allocate(bytes, align_of::<u64>())?
            .cast::<u64>();
        for (i, &word) in tail.iter().enumerate() {
            // SAFETY: `i < count <= actual`, within the fresh aligned `'id`
            // arena slot.
            unsafe { dst.add(i).write(word.bits()) };
        }
        // SAFETY: `dst` is non-null aligned storage in this monotonic `'id`
        // arena holding `count` initialized `u64` words living for `'id`.
        Ok(unsafe { std::slice::from_raw_parts(dst, count) })
    }

    /// Allocate `&self[base..]` as a length-prefixed [`TypedKeyPrefixed`]
    /// directly in `arena`.
    #[inline(always)]
    pub fn alloc_tail_typed_prefixed(
        &self,
        base: usize,
        arena: MonotonicArena<'a>,
    ) -> Result<TypedKeyPrefixed<'a, P0, P1, P2>, BadAlloc>
    where
        P0: 'a,
        P1: 'a,
        P2: 'a,
    {
        // SAFETY: short shared borrow of `self`; `alloc_typed_key_prefixed`
        // only calls the monotonic arena allocator and writes `TypedKeyWord`s.
        let words = unsafe { &*self.raw() };
        let Some(tail) = words.get(base..) else {
            crate::node::index_out_of_bounds()
        };
        arena.alloc_typed_key_prefixed(tail)
    }
}

impl<'a, P0, P1, P2, Value: Copy + CppDefault>
    StorageSlot<FlatMap<TypedKeyPrefixed<'a, P0, P1, P2>, Value, FnvTypedKeyHash>>
{
    /// Probe the map against `&words[base..]` stored in a separate
    /// `StorageSlot<Vec<TypedKeyWord>>`, without allocating or running user
    /// code.
    #[inline(always)]
    pub fn find_typed_key_tail<'b>(
        &self,
        words: &StorageSlot<Vec<TypedKeyWord<'b, P0, P1, P2>>>,
        base: usize,
    ) -> Option<Value> {
        // SAFETY: `self` (`FlatMap`) and `words` (`Vec<TypedKeyWord>`) are
        // distinct storage slots; both shared borrows end before return and
        // only run inert FNV hashing and word-bit comparison inside
        // `cppgm_memory`.
        unsafe {
            let slice = &*words.raw();
            let Some(tail) = slice.get(base..) else {
                crate::node::index_out_of_bounds()
            };
            (&*self.raw()).get_by(tail).copied()
        }
    }
}

impl<'a, Value: Copy + CppDefault> StorageSlot<FlatMap<KeySlice<'a, u64>, Value, FnvU64SliceHash>> {
    /// Probe a `KeySlice<'a, u64>` map against `&words[base..]` stored in a
    /// separate `StorageSlot<Vec<TypedKeyWord>>`, without allocating or
    /// running user code.
    #[inline(always)]
    pub fn find_typed_key_tail<P0, P1, P2>(
        &self,
        words: &StorageSlot<Vec<TypedKeyWord<'_, P0, P1, P2>>>,
        base: usize,
    ) -> Option<Value> {
        // SAFETY: `self` (`FlatMap`) and `words` (`Vec<TypedKeyWord>`) are
        // distinct storage slots; both shared borrows end before return and
        // only run inert FNV hashing and word-bit comparison inside
        // `cppgm_memory`.
        unsafe {
            let slice = &*words.raw();
            let Some(tail) = slice.get(base..) else {
                crate::node::index_out_of_bounds()
            };
            (&*self.raw()).get_by(tail).copied()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FnvTypedKeyHash, LengthPrefixedTypedKeyLink, TypedKeyPrefixed, TypedKeyWord};
    use crate::arena_h::{Arena, KeySlice, MonotonicArena};
    use crate::arena_link::Link;
    use crate::derived::Derived;
    use crate::flat_map_h::FlatMap;
    use crate::map_slots::{FnvU64SliceHash, fnv_u64_slice_hash};
    use crate::node::DraftVal;
    use crate::storage_slot::StorageSlot;
    use crate::zeroed::Zeroed;
    use std::cell::Cell;

    // Deliberately non-Copy pointee types to verify TypedKeyWord/TypedKeyPrefixed
    // do not require P0/P1/P2: Copy, plus a Derived hierarchy for P1 (GraphRef)
    // to verify whole-record provenance survives storage and arena copies.
    struct TypeNode {
        id: u32,
        tag: Cell<u32>,
    }
    #[repr(C)]
    struct BaseEntity {
        kind: u8,
        name: [u8; 4],
    }
    #[repr(C)]
    struct DerivedEntity {
        base: BaseEntity,
        extra: Cell<u64>,
    }
    // SAFETY: `DerivedEntity` is `#[repr(C)]` with `BaseEntity` first at offset
    // 0, and `kind == 7` is used only for `DerivedEntity` allocations.
    unsafe impl Derived for DerivedEntity {
        type Base = BaseEntity;
        fn matches(base: &BaseEntity) -> bool {
            base.kind == 7
        }
    }
    struct IdentNode {
        name: [u8; 4],
    }
    struct ParamNode {
        depth: u16,
        key: LengthPrefixedTypedKeyLink<TypeNode, BaseEntity, IdentNode>,
        other: Link<ParamNode>,
    }

    impl Zeroed for ParamNode {
        const ZEROED: Self = Self {
            depth: 0,
            key: Zeroed::ZEROED,
            other: Zeroed::ZEROED,
        };
    }

    #[test]
    fn typed_key_round_trip_hash_equality_and_provenance() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);

        let t0 = arena
            .alloc_node(TypeNode {
                id: 101,
                tag: Cell::new(7),
            })
            .unwrap();
        let t1 = arena
            .alloc_node(TypeNode {
                id: 202,
                tag: Cell::new(9),
            })
            .unwrap();
        let ent0 = arena
            .alloc_node(DerivedEntity {
                base: BaseEntity {
                    kind: 7,
                    name: *b"fn0!",
                },
                extra: Cell::new(0x1234_5678_9abc_def0),
            })
            .unwrap();
        let id0 = arena.alloc_node(IdentNode { name: *b"foo!" }).unwrap();
        let p0 = arena
            .alloc_node(ParamNode {
                depth: 3,
                key: LengthPrefixedTypedKeyLink::null(),
                other: Link::null(),
            })
            .unwrap();

        // Empty key edge case.
        let empty = arena
            .alloc_typed_key_prefixed::<TypeNode, BaseEntity, IdentNode>(&[])
            .unwrap();
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
        assert_eq!(empty.get(0), None);
        assert_eq!(empty.fnv_hash(), fnv_u64_slice_hash(&[]));
        assert_eq!(empty.fnv_hash_from(0), fnv_u64_slice_hash(&[]));
        assert!(empty.equals_words(&[]));
        assert!(empty.tail_eq(empty, 0));

        // Copy empty key into a fresh arena allocation.
        let empty_copy = arena.copy_typed_key_prefixed(empty).unwrap();
        assert!(!empty_copy.ptr_eq(empty));
        assert_eq!(empty_copy, empty);
        assert!(empty_copy.tail_eq(empty, 0));

        // Multi-byte tag packing (9 words -> 3 tag bytes: 4 + 4 + 1).
        let words = [
            TypedKeyWord::Word(0xdead_beef_0001),
            TypedKeyWord::P0(Some(t0.as_ref())),
            TypedKeyWord::P0(None),
            TypedKeyWord::P1(Some(ent0.as_graph_ref().upcast())),
            TypedKeyWord::P2(Some(id0.as_ref())),
            TypedKeyWord::Word(42),
            TypedKeyWord::P1(None),
            TypedKeyWord::P2(None),
            TypedKeyWord::P0(Some(t1.as_ref())),
        ];
        let prefixed = arena.alloc_typed_key_prefixed(&words).unwrap();
        assert_eq!(prefixed.len(), 9);
        assert!(!prefixed.is_empty());
        assert_eq!(prefixed.get(9), None);

        // Verify strict-provenance reads through dereferenced pointees, including
        // whole-record Derived downcast on P1!
        assert_eq!(prefixed.at(0), TypedKeyWord::Word(0xdead_beef_0001));
        assert!(prefixed.at(0).as_p0().is_none());
        assert_eq!(prefixed.at(1).as_p0().unwrap().id, 101);
        assert_eq!(prefixed.at(1).as_p0().unwrap().tag.get(), 7);
        assert!(prefixed.at(1).as_p1().is_none());
        assert!(prefixed.at(2).as_p0().is_none());
        assert_eq!(prefixed.word_bits(2), 0);
        let recovered_ent = prefixed.at(3).as_p1().unwrap();
        assert_eq!(recovered_ent.name, *b"fn0!");
        let recovered_derived = recovered_ent.downcast::<DerivedEntity>().unwrap();
        assert_eq!(recovered_derived.extra.get(), 0x1234_5678_9abc_def0);
        assert_eq!(prefixed.at(4).as_p2().unwrap().name, *b"foo!");
        assert_eq!(prefixed.word_bits(5), 42);
        assert!(prefixed.at(6).as_p1().is_none());
        assert!(prefixed.at(7).as_p2().is_none());
        assert_eq!(prefixed.at(8).as_p0().unwrap().id, 202);
        // Interior mutation on pointee and derived extra observed through recovered refs.
        t0.as_ref().tag.set(55);
        ent0.as_ref().extra.set(0xfeed_face);
        assert_eq!(prefixed.at(1).as_p0().unwrap().tag.get(), 55);
        assert_eq!(
            prefixed
                .at(3)
                .as_p1()
                .unwrap()
                .downcast::<DerivedEntity>()
                .unwrap()
                .extra
                .get(),
            0xfeed_face
        );

        // Verify FNV hash and fnv_hash_from match `fnv_u64_slice_hash` bit-for-bit.
        let raw_bits: Vec<u64> = words.iter().map(|w| w.bits()).collect();
        assert_eq!(prefixed.fnv_hash(), fnv_u64_slice_hash(&raw_bits));
        for start in 0..=words.len() {
            assert_eq!(
                prefixed.fnv_hash_from(start),
                fnv_u64_slice_hash(&raw_bits[start..])
            );
        }
        assert!(prefixed.equals_words(&words));

        // Copy into a fresh arena allocation and verify exact provenance on all
        // recovered pointers (P0, P1 derived downcast, P2) under Miri SB+TB!
        let copied = arena.copy_typed_key_prefixed(prefixed).unwrap();
        assert!(!copied.ptr_eq(prefixed));
        assert_eq!(copied, prefixed);
        assert_eq!(copied.fnv_hash(), prefixed.fnv_hash());
        assert_eq!(copied.fnv_hash_from(2), prefixed.fnv_hash_from(2));
        assert!(copied.tail_eq(prefixed, 0));
        assert!(copied.tail_eq(prefixed, 2));
        assert!(copied.tail_eq(prefixed, 9));
        assert_eq!(copied.at(1).as_p0().unwrap().tag.get(), 55);
        let copied_derived = copied
            .at(3)
            .as_p1()
            .unwrap()
            .downcast::<DerivedEntity>()
            .unwrap();
        assert_eq!(copied_derived.extra.get(), 0xfeed_face);
        copied_derived.extra.set(0x9999);
        assert_eq!(ent0.as_ref().extra.get(), 0x9999);
        assert_eq!(copied.at(4).as_p2().unwrap().name, *b"foo!");
        assert_eq!(copied.at(8).as_p0().unwrap().id, 202);

        // tail_eq with differing prefix words [0..2] and identical tail [2..].
        let mut alt_words = words;
        alt_words[0] = TypedKeyWord::Word(0x1111);
        alt_words[1] = TypedKeyWord::Word(0x2222);
        let alt = arena.alloc_typed_key_prefixed(&alt_words).unwrap();
        assert_ne!(prefixed, alt);
        assert!(!prefixed.tail_eq(alt, 0));
        assert!(!prefixed.tail_eq(alt, 1));
        assert!(prefixed.tail_eq(alt, 2));
        assert_eq!(prefixed.fnv_hash_from(2), alt.fnv_hash_from(2));
        assert!(!prefixed.tail_eq(empty, 0));

        // ArenaNode / DraftVal set & copy integration.
        p0.set_typed_key_prefixed(|n| &n.key, Some(prefixed));
        assert!(!p0.as_ref().key.is_null());
        let linked = p0.as_ref().key.get().unwrap();
        assert!(linked.ptr_eq(prefixed));
        assert_eq!(linked.at(1).as_p0().unwrap().id, 101);
        assert_eq!(
            linked
                .at(3)
                .as_p1()
                .unwrap()
                .downcast::<DerivedEntity>()
                .unwrap()
                .extra
                .get(),
            0x9999
        );

        let p1 = arena.alloc_node(ParamNode::ZEROED).unwrap();
        p1.copy_typed_key_prefixed(|n| &n.key, p0.as_ref(), |n| &n.key);
        assert!(p1.as_ref().key.ptr_eq(&p0.as_ref().key));
        assert_eq!(
            p1.as_ref().key.get().unwrap().at(4).as_p2().unwrap().name,
            *b"foo!"
        );
        assert_eq!(p0.as_ref().depth, 3);

        let mut draft = DraftVal::<ParamNode>::zeroed();
        draft.set_typed_key_prefixed(|n| &n.key, Some(empty));
        assert!(draft.key.get().unwrap().ptr_eq(empty));
        draft.copy_typed_key_prefixed(|n| &n.key, p0.as_ref(), |n| &n.key);
        assert!(draft.key.get().unwrap().ptr_eq(prefixed));
        let materialized = arena.alloc_draft(draft).unwrap();
        assert!(materialized.as_ref().key.get().unwrap().ptr_eq(prefixed));
    }

    #[test]
    fn storage_slot_typed_key_vec_and_flat_map_probe() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let t0 = arena
            .alloc_node(TypeNode {
                id: 5,
                tag: Cell::new(1),
            })
            .unwrap();
        let ent0 = arena
            .alloc_node(DerivedEntity {
                base: BaseEntity {
                    kind: 7,
                    name: *b"ent!",
                },
                extra: Cell::new(77),
            })
            .unwrap();
        let id0 = arena.alloc_node(IdentNode { name: *b"abcd" }).unwrap();

        let buf: StorageSlot<Vec<TypedKeyWord<'_, TypeNode, BaseEntity, IdentNode>>> =
            StorageSlot::new(Vec::new());
        buf.reserve(16).unwrap();
        buf.push_u64(0x10).unwrap(); // prefix before base = 1
        let base = buf.len();
        buf.push_u64(0x0100).unwrap();
        buf.bitor_at(base, 0x0003);
        assert_eq!(buf.at_u64(base), 0x0103);
        buf.push_p0(Some(t0.as_ref())).unwrap();
        buf.push_p1(Some(ent0.as_graph_ref().upcast())).unwrap();
        buf.push_p2(Some(id0.as_ref())).unwrap();
        buf.push_p2(None).unwrap();

        let key = buf.alloc_tail_typed_prefixed(base, arena).unwrap();
        assert_eq!(key.len(), 5);
        assert_eq!(key.word_bits(0), 0x0103);
        assert_eq!(key.at(1).as_p0().unwrap().id, 5);
        assert_eq!(
            key.at(2)
                .as_p1()
                .unwrap()
                .downcast::<DerivedEntity>()
                .unwrap()
                .extra
                .get(),
            77
        );
        assert_eq!(key.at(3).as_p2().unwrap().name, *b"abcd");
        assert!(key.at(4).as_p2().is_none());

        // `copy_u64_tail_to_arena` collects exact `.bits()` without heap alloc.
        let bits_slice = buf.copy_u64_tail_to_arena(base, arena).unwrap();
        assert_eq!(bits_slice.len(), 5);
        assert_eq!(bits_slice[0], 0x0103);
        assert_eq!(bits_slice[1], std::ptr::from_ref(t0.as_ref()).addr() as u64);
        assert_eq!(bits_slice[2], ent0.as_ptr().addr() as u64);
        assert_eq!(
            bits_slice[3],
            std::ptr::from_ref(id0.as_ref()).addr() as u64
        );
        assert_eq!(bits_slice[4], 0);
        assert_eq!(buf.fnv_hash_tail(base), fnv_u64_slice_hash(bits_slice));
        assert_eq!(buf.fnv_hash_tail(base), key.fnv_hash());

        // Empty tail copy_u64_tail_to_arena.
        let empty_bits = buf.copy_u64_tail_to_arena(buf.len(), arena).unwrap();
        assert!(empty_bits.is_empty());

        // FlatMap<TypedKeyPrefixed> + find_typed_key_tail.
        let map: StorageSlot<
            FlatMap<TypedKeyPrefixed<'_, TypeNode, BaseEntity, IdentNode>, u32, FnvTypedKeyHash>,
        > = StorageSlot::new(FlatMap::new());
        assert_eq!(map.find_typed_key_tail(&buf, base), None);
        map.insert(&key, &777).unwrap();
        assert_eq!(map.find(&key), Some(777));
        assert_eq!(map.find_typed_key_tail(&buf, base), Some(777));

        // FlatMap<KeySlice<u64>, ..., FnvU64SliceHash> + find_typed_key_tail (constraint_atoms_).
        let u64_map: StorageSlot<FlatMap<KeySlice<'_, u64>, u32, FnvU64SliceHash>> =
            StorageSlot::new(FlatMap::new());
        assert_eq!(u64_map.find_typed_key_tail(&buf, base), None);
        u64_map
            .insert(&KeySlice::from_slice(bits_slice), &888)
            .unwrap();
        assert_eq!(u64_map.find_typed_key_tail(&buf, base), Some(888));
        assert_eq!(u64_map.find_typed_key_tail(&buf, 0), None);

        // Halves equal test.
        let middle = buf.len();
        buf.push_u64(0x0103).unwrap();
        buf.push_p0(Some(t0.as_ref())).unwrap();
        buf.push_p1(Some(ent0.as_graph_ref().upcast())).unwrap();
        buf.push_p2(Some(id0.as_ref())).unwrap();
        buf.push_p2(None).unwrap();
        assert!(buf.halves_equal(base, middle));
        buf.push_u64(9).unwrap();
        assert!(!buf.halves_equal(base, middle));
    }

    #[test]
    #[should_panic(expected = "bitor_at requires TypedKeyWord::Word")]
    fn bitor_at_on_pointer_panics() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let t0 = arena
            .alloc_node(TypeNode {
                id: 1,
                tag: Cell::new(0),
            })
            .unwrap();
        let buf: StorageSlot<Vec<TypedKeyWord<'_, TypeNode, BaseEntity, IdentNode>>> =
            StorageSlot::new(Vec::new());
        buf.push_p0(Some(t0.as_ref())).unwrap();
        buf.bitor_at(0, 1);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn typed_key_at_oob_panics() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let key = arena
            .alloc_typed_key_prefixed::<TypeNode, BaseEntity, IdentNode>(&[TypedKeyWord::Word(1)])
            .unwrap();
        let _ = key.at(1);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn typed_key_fnv_hash_from_oob_panics() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let key = arena
            .alloc_typed_key_prefixed::<TypeNode, BaseEntity, IdentNode>(&[TypedKeyWord::Word(1)])
            .unwrap();
        let _ = key.fnv_hash_from(2);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn typed_key_tail_eq_oob_panics() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let key = arena
            .alloc_typed_key_prefixed::<TypeNode, BaseEntity, IdentNode>(&[TypedKeyWord::Word(1)])
            .unwrap();
        let _ = key.tail_eq(key, 2);
    }

    #[test]
    #[should_panic]
    fn set_typed_key_prefixed_rejects_external_field() {
        let mut backing = Arena::new();
        let arena = MonotonicArena::from_mut(&mut backing);
        let p1 = arena.alloc_node(ParamNode::ZEROED).unwrap();
        let p2 = arena.alloc_node(ParamNode::ZEROED).unwrap();
        p1.set_link(|n| &n.other, Some(p2));
        let empty = arena
            .alloc_typed_key_prefixed::<TypeNode, BaseEntity, IdentNode>(&[])
            .unwrap();
        p1.set_typed_key_prefixed(|n| &n.other.get().unwrap().key, Some(empty));
    }
}
