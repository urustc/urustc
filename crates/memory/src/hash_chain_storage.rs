// SPDX-License-Identifier: Apache-2.0

//! Record layouts and the terminal destruction of a detached hash chain.
//! Lookup, insertion order and bucket growth stay with the compiler map.

use super::owned::Owned;
use std::ptr::NonNull;

pub type Link<K, V> = Option<NonNull<Entry<K, V>>>;

/// The part of every record: the link, the key and the value.
pub struct Entry<K, V> {
    pub next: Link<K, V>,
    pub key: K,
    pub value: V,
}

/// The record of a key type that stores its hash. Links name its entry, at
/// offset 0.
#[repr(C)]
pub struct WithHash<K, V> {
    pub entry: Entry<K, V>,
    pub hash: u64,
}

/// Drop the entries of the chain starting at `link` in chain order, each
/// key before its record, releasing each record as an `R`.
///
/// # Safety
/// `link` is `None` or starts a chain of live records of a map with these
/// key and value types, whose records are all `R` records with the entry
/// at offset 0, and which nothing else reaches afterwards.
#[inline]
pub unsafe fn release_chain<R, K, V>(mut link: Link<K, V>) {
    while let Some(entry) = link {
        // SAFETY: the entry is live; its successor is read before it is
        // released, and each record is reconstructed exactly once, as its
        // own type, from the pointer its owner gave up in into_link.
        unsafe {
            link = (*entry.as_ptr()).next;
            drop(Owned::from_raw(entry.cast::<R>().as_ptr()));
        }
    }
}

pub mod unordered_map {
    //! The owning hash-map view of this module's entry chain.
    //!
    //! A unique-key hash map whose bucket counts, entry order and heap requests
    //! are fixed, because the compiler's outputs and allocation traces depend on
    //! them, and the byte hash (MurmurHash64A) used for its string keys.
    //!
    //! Each entry is one heap record holding a link, the key, the value and, for
    //! key types that store it (`MapKey::STORES_HASH`), the key's hash, computed
    //! once at insertion; for the others the hash of a stored key is computed
    //! again wherever it is needed. All entries form one forward chain
    //! in which the entries of each bucket are contiguous. A bucket's slot is
    //! empty (`None`) for an empty bucket, `FRONT` when the bucket's run starts the
    //! chain, and otherwise names the entry just before the run: its anchor. A new
    //! key goes to the front of its bucket's run, or to the front of the whole
    //! chain when its bucket is empty, so every insertion costs O(1).
    //!
    //! The map owns its entries through raw links. Its invariants, which every
    //! `unsafe` block below relies on:
    //! * `head` and every entry's `next` are `None` or name a live entry made by
    //!   `Prepared::new` and released only by `release_chain`; following them
    //!   from `head` reaches each of the `size` entries exactly once. A link keeps
    //!   the provenance of its whole record, which is a `WithHash` for key types
    //!   that store the hash and a bare `Entry` for the others.
    //! * `slots` is empty, or holds one slot per bucket. Each slot is `None`,
    //!   `Some(FRONT)` or `Some` of an entry in the chain, as described above.
    //! * Entries are linked only after a growth has succeeded, and nothing makes
    //!   `slots` shorter afterwards, so `size > 0` or `threshold > 0` implies that
    //!   `slots` is not empty.
    //! * `stores_hash` is `K::STORES_HASH`, set by `new`, so `Drop`, which has no
    //!   bounds, releases each record as the type it was made as.
    //! * `&self` or `&mut self` governs every access to the entries.

    use super::{Entry, Link, WithHash, release_chain};
    use crate::BadAlloc;
    use crate::byte_hash::hash_bytes;
    use crate::byte_string::{ByteString, StringError};
    use crate::owned::Owned;
    use crate::prime_rehash::PRIMES;
    use std::hash::Hasher;
    use std::marker::PhantomData;
    type MapStorageTypes<K, V, P> = PhantomData<(K, V, fn() -> P)>;
    use std::num::NonZeroUsize;
    use std::ptr::NonNull;

    /// The hash state: the hash of the bytes last written, or the last `u64`
    /// written, unchanged. Each write replaces the state.
    #[derive(Default)]
    pub struct CppHasher(u64);

    impl Hasher for CppHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            self.0 = hash_bytes(bytes);
        }

        fn write_u64(&mut self, value: u64) {
            self.0 = value;
        }
    }

    pub struct PathKey(pub ByteString);

    pub trait MapKey: Sized {
        type View: ?Sized;
        const SMALL: usize;
        /// Whether each entry record also holds its key's hash, computed once at
        /// insertion. For key types that do not store it, the hash of a stored
        /// key is computed again wherever it is needed, and lookups compare keys
        /// without first comparing hashes.
        const STORES_HASH: bool = true;
        fn view(&self) -> &Self::View;
        fn key_hash(view: &Self::View) -> u64;
        fn key_equal(left: &Self::View, right: &Self::View) -> bool;
        fn copy_key(view: &Self::View) -> Result<Self, StringError>;
    }

    impl MapKey for PathKey {
        type View = [u8];
        const SMALL: usize = 20;
        fn view(&self) -> &[u8] {
            self.0.as_bytes()
        }
        fn key_hash(view: &[u8]) -> u64 {
            hash_bytes(view)
        }
        fn key_equal(left: &[u8], right: &[u8]) -> bool {
            left == right
        }
        fn copy_key(view: &[u8]) -> Result<Self, StringError> {
            ByteString::from_bytes(view).map(PathKey)
        }
    }

    impl MapKey for u64 {
        type View = u64;
        const SMALL: usize = 0;
        const STORES_HASH: bool = false;
        fn view(&self) -> &u64 {
            self
        }
        fn key_hash(view: &u64) -> u64 {
            *view
        }
        fn key_equal(left: &u64, right: &u64) -> bool {
            left == right
        }
        fn copy_key(view: &u64) -> Result<Self, StringError> {
            Ok(*view)
        }
    }

    /// A record requested and built but not yet linked. Dropping it drops the
    /// key, then releases the record.
    enum Prepared<K, V> {
        Plain(Owned<Entry<K, V>>),
        WithHash(Owned<WithHash<K, V>>),
    }

    impl<K: MapKey, V> Prepared<K, V> {
        /// Request the record, then build its entry; a failure to build it
        /// releases the record and passes the error on.
        fn new(
            hash: u64,
            make: impl FnOnce() -> Result<Entry<K, V>, StringError>,
        ) -> Result<Self, StringError> {
            const {
                // The record is the link, the key and value laid out as a C pair,
                // and the hash when the key type stores it. The link is one word.
                let (key, value) = (std::mem::size_of::<K>(), std::mem::size_of::<V>());
                let (key_align, value_align) =
                    (std::mem::align_of::<K>(), std::mem::align_of::<V>());
                let pair_align = if key_align > value_align {
                    key_align
                } else {
                    value_align
                };
                let pair = (key.next_multiple_of(value_align) + value).next_multiple_of(pair_align);
                let stored = if K::STORES_HASH { 8 } else { 0 };
                let record = if K::STORES_HASH {
                    std::mem::size_of::<WithHash<K, V>>()
                } else {
                    std::mem::size_of::<Entry<K, V>>()
                };
                let link = std::mem::size_of::<Link<K, V>>();
                let alignment = if link > pair_align { link } else { pair_align };
                // wasm32 Rust can place a four-byte link in the tail padding
                // of a (u64, u32) pair. Keep the native C++ size check exact.
                let entry = if link == 4 {
                    (link + key + value).next_multiple_of(alignment)
                } else {
                    8 + pair
                };
                let offset = if K::STORES_HASH {
                    entry.next_multiple_of(8)
                } else {
                    entry
                };
                assert!(record == offset + stored);
                assert!(std::mem::align_of::<Entry<K, V>>() == alignment);
            }
            if K::STORES_HASH {
                Owned::try_new_with(|| {
                    Ok(WithHash {
                        entry: make()?,
                        hash,
                    })
                })
                .map(Self::WithHash)
            } else {
                Owned::try_new_with(make).map(Self::Plain)
            }
        }

        /// Give the record to the chain as a link to its entry.
        fn into_link(self) -> NonNull<Entry<K, V>> {
            let record = match self {
                Self::Plain(record) => record.into_raw(),
                Self::WithHash(record) => record.into_raw().cast(),
            };
            NonNull::new(record).expect("an owned record is never null")
        }
    }

    /// The slot value of the bucket whose run starts the chain. Entries are
    /// 8-byte aligned, so address 1 never names one.
    fn front<K, V>() -> NonNull<Entry<K, V>> {
        NonNull::without_provenance(NonZeroUsize::MIN)
    }

    /// The compiler owns the static-insertion termination route. The map keeps
    /// only its type marker, so allocation layouts and live storage do not change.
    pub trait StaticMapFailure {
        fn terminate(error: StringError) -> !;
    }

    pub struct UnorderedMap<K, V, P> {
        // One slot per bucket; its length is the bucket count, and no storage
        // exists before the first successful growth.
        slots: Box<[Link<K, V>]>,
        // The first entry of the chain.
        head: Link<K, V>,
        size: usize,
        // The entry count that triggers the next growth check: zero before the
        // first successful growth, usize::MAX once the largest count is reached.
        threshold: usize,
        // K::STORES_HASH, recorded by new() for Drop, which has no bounds: whether
        // this map's records are WithHash records or bare entries.
        stores_hash: bool,
        _owns: MapStorageTypes<K, V, P>,
    }
    const _: () =
        assert!(std::mem::size_of::<UnorderedMap<PathKey, u32, ()>>() == 6 * size_of::<usize>());
    const _: () =
        assert!(std::mem::align_of::<UnorderedMap<PathKey, u32, ()>>() == size_of::<usize>());
    const _: () =
        assert!(std::mem::size_of::<UnorderedMap<u64, u32, ()>>() == 6 * size_of::<usize>());
    const _: () =
        assert!(std::mem::size_of::<UnorderedMap<PathKey, (), ()>>() == 6 * size_of::<usize>());

    impl<K: MapKey, V: Copy, P> Default for UnorderedMap<K, V, P> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<K: MapKey, V: Copy, P> UnorderedMap<K, V, P> {
        pub fn new() -> Self {
            Self {
                slots: Box::default(),
                head: None,
                size: 0,
                threshold: 0,
                stores_hash: K::STORES_HASH,
                _owns: PhantomData,
            }
        }

        pub fn clear(&mut self) {
            let chain = self.head.take();
            // SAFETY: the chain is this map's, its records are WithHash exactly
            // when the key type stores the hash, and nothing reaches it once the
            // head is taken.
            unsafe {
                if K::STORES_HASH {
                    release_chain::<WithHash<K, V>, _, _>(chain);
                } else {
                    release_chain::<Entry<K, V>, _, _>(chain);
                }
            }
            self.slots.fill(None);
            self.size = 0;
        }

        pub fn size(&self) -> usize {
            self.size
        }

        pub fn find(&self, key: &K::View) -> Option<V> {
            self.lookup::<false>(key).ok().map(|entry| entry.value)
        }

        pub fn emplace(&mut self, key: &K::View, value: V) -> Result<(), StringError> {
            match self.lookup::<true>(key) {
                Ok(_) => Ok(()),
                Err(hash) => self.insert(hash, || {
                    Ok(Entry {
                        next: None,
                        key: K::copy_key(key)?,
                        value,
                    })
                }),
            }
        }

        pub fn emplace_or_existing(
            &mut self,
            key: &K::View,
            value: V,
        ) -> Result<Option<V>, StringError> {
            match self.lookup::<true>(key) {
                Ok(entry) => Ok(Some(entry.value)),
                Err(hash) => self
                    .insert(hash, || {
                        Ok(Entry {
                            next: None,
                            key: K::copy_key(key)?,
                            value,
                        })
                    })
                    .map(|()| None),
            }
        }

        pub fn emplace_owned(&mut self, key: K, value: V) -> Result<(), StringError> {
            match self.lookup::<true>(key.view()) {
                // The given key is dropped on return.
                Ok(_) => Ok(()),
                Err(hash) => self.insert(hash, move || {
                    Ok(Entry {
                        next: None,
                        key,
                        value,
                    })
                }),
            }
        }

        /// As emplace, but every failure ends the process. A refused bucket array
        /// terminates while the prepared record is still held.
        pub fn emplace_static(&mut self, key: &K::View, value: V)
        where
            P: StaticMapFailure,
        {
            let Err(hash) = self.lookup::<true>(key) else {
                return;
            };
            let record = match Prepared::new(hash, || {
                Ok(Entry {
                    next: None,
                    key: K::copy_key(key)?,
                    value,
                })
            }) {
                Ok(record) => record,
                Err(error) => P::terminate(error),
            };
            if self.size >= self.threshold && self.grow().is_err() {
                P::terminate(StringError::Allocation(BadAlloc));
            }
            self.link(record.into_link(), hash);
        }

        /// The hash of the key in the entry at `link`: the stored one, or for key
        /// types that do not store it, the key's hash computed again.
        ///
        /// # Safety
        /// `link` names a live entry of a map with these key and value types, and
        /// no exclusive borrow of that entry is live.
        unsafe fn hash_of(link: NonNull<Entry<K, V>>) -> u64 {
            if K::STORES_HASH {
                // SAFETY: records of key types that store the hash are WithHash,
                // whose entry is at offset 0, and links keep the provenance of the
                // whole record.
                unsafe { (*link.cast::<WithHash<K, V>>().as_ptr()).hash }
            } else {
                // SAFETY: the entry is live and not exclusively borrowed.
                K::key_hash(unsafe { link.as_ref() }.key.view())
            }
        }

        /// The entry whose key equals `key`, or `Err` of the key's hash when there
        /// is none. Up to `SMALL` entries the chain is scanned from the front with
        /// no hash; then the hash is computed only for an absent key, and only
        /// when `HASH_ABSENT`. Above `SMALL` the hash is computed once and only
        /// the key's bucket is searched, comparing stored hashes, where the key
        /// type stores them, before keys.
        fn lookup<const HASH_ABSENT: bool>(&self, key: &K::View) -> Result<&Entry<K, V>, u64> {
            if self.size <= K::SMALL {
                let mut link = self.head;
                while let Some(entry) = link {
                    // SAFETY: chain links name live entries of this map, and the
                    // shared borrow of the map excludes changes to them.
                    let entry = unsafe { entry.as_ref() };
                    if K::key_equal(key, entry.key.view()) {
                        return Ok(entry);
                    }
                    link = entry.next;
                }
                return Err(if HASH_ABSENT { K::key_hash(key) } else { 0 });
            }
            let hash = K::key_hash(key);
            let count = NonZeroUsize::new(self.slots.len()).expect("nonempty map buckets");
            let bucket = hash as usize % count;
            let Some(anchor) = self.slots[bucket] else {
                return Err(hash);
            };
            // SAFETY: a nonempty slot is FRONT or names a live entry, and the
            // bucket's run, never empty, starts at the head or at the anchor's
            // successor. The shared borrow of the map excludes changes.
            let mut link = if anchor == front() {
                self.head
            } else {
                // SAFETY: the slot names a live anchor, as established above.
                unsafe { anchor.as_ref() }.next
            }
            .expect("nonempty bucket run");
            loop {
                // SAFETY: chain links name live entries of this map, and the
                // shared borrow of the map excludes changes to them.
                let entry = unsafe { link.as_ref() };
                // SAFETY: as above; only shared borrows of the entry are live.
                if (!K::STORES_HASH || unsafe { Self::hash_of(link) } == hash)
                    && K::key_equal(key, entry.key.view())
                {
                    return Ok(entry);
                }
                let Some(next) = entry.next else {
                    return Err(hash);
                };
                // SAFETY: as above.
                if unsafe { Self::hash_of(next) } as usize % count != bucket {
                    return Err(hash);
                }
                link = next;
            }
        }

        /// Insertion of an absent key with the given hash: request the record,
        /// then build the entry, then grow if needed, then link. On an error every
        /// request made so far is released, the key before its record, and the
        /// map is as it was.
        fn insert(
            &mut self,
            hash: u64,
            make: impl FnOnce() -> Result<Entry<K, V>, StringError>,
        ) -> Result<(), StringError> {
            let record = Prepared::new(hash, make)?;
            if self.size >= self.threshold {
                // A refusal drops the prepared record on return.
                self.grow()?;
            }
            self.link(record.into_link(), hash);
            Ok(())
        }

        /// Put the new entry, whose key has `hash`, at the front of its bucket's
        /// run, or at the front of the chain when its bucket is empty. The bucket
        /// array exists.
        fn link(&mut self, entry: NonNull<Entry<K, V>>, hash: u64) {
            let count = NonZeroUsize::new(self.slots.len()).expect("grown map buckets");
            let bucket = hash as usize % count;
            let place = match self.slots[bucket] {
                None => {
                    if let Some(former) = self.head {
                        // SAFETY: the head is a live entry of this map, and no
                        // borrow of it is live.
                        let former_bucket = unsafe { Self::hash_of(former) } as usize % count;
                        self.slots[former_bucket] = Some(entry);
                    }
                    self.slots[bucket] = Some(front());
                    &mut self.head
                }
                Some(anchor) if anchor == front() => &mut self.head,
                // SAFETY: the anchor is a live entry of this map other than the
                // new one; the exclusive borrow of the map excludes other access.
                Some(anchor) => unsafe { &mut (*anchor.as_ptr()).next },
            };
            // SAFETY: the new record is owned by this map alone and no reference
            // to it exists yet.
            unsafe { (*entry.as_ptr()).next = *place };
            *place = Some(entry);
            self.size += 1;
        }

        /// The growth step for an insertion that would exceed the threshold.
        /// Either nothing changes and BadAlloc is returned (the bucket array was
        /// refused), or every entry is relinked into the new array before the old
        /// one is released.
        fn grow(&mut self) -> Result<(), BadAlloc> {
            let buckets = self.slots.len().max(1);
            let mut need = self.size + 1;
            if self.threshold == 0 {
                need = need.max(11);
            }
            if need < buckets {
                self.threshold = buckets;
                return Ok(());
            }
            let wanted = need.saturating_add(1).max(buckets.saturating_mul(2));
            let last = PRIMES.len() - 1;
            let index = PRIMES[..last].partition_point(|&prime| prime < wanted);
            let count = PRIMES[index];
            let mut slots = Vec::new();
            slots.try_reserve_exact(count).map_err(|_| BadAlloc)?;
            slots.resize(count, None);
            // The capacity is exactly count, so this keeps the allocation.
            let mut slots = slots.into_boxed_slice();
            self.relink(&mut slots);
            // Assignment releases the previous array, if any.
            self.slots = slots;
            self.threshold = if index == last - 1 { usize::MAX } else { count };
            Ok(())
        }

        /// Rebuild the chain and its anchors for the empty `slots`: each entry,
        /// in the old chain order, goes to the front of its new bucket's run, or
        /// to the front of the chain when the bucket has not been seen yet.
        fn relink(&mut self, slots: &mut [Link<K, V>]) {
            let Some(count) = NonZeroUsize::new(slots.len()) else {
                return;
            };
            let mut link = self.head.take();
            let mut head: Link<K, V> = None;
            let mut head_bucket = 0;
            while let Some(entry) = link {
                // SAFETY: the walk reaches each live entry of this map once, and
                // no borrow of this entry is live yet.
                let bucket = unsafe { Self::hash_of(entry) } as usize % count;
                // SAFETY: as above; the exclusive borrow of the map excludes other
                // access while this reference lives.
                let current = unsafe { &mut *entry.as_ptr() };
                link = current.next;
                match slots[bucket] {
                    None => {
                        current.next = head;
                        if head.is_some() {
                            slots[head_bucket] = Some(entry);
                        }
                        head = Some(entry);
                        slots[bucket] = Some(front());
                        head_bucket = bucket;
                    }
                    Some(anchor) if anchor == front() => {
                        current.next = head;
                        head = Some(entry);
                    }
                    Some(anchor) => {
                        // SAFETY: the anchor is a live entry already placed in
                        // the new chain, so distinct from `current`; the
                        // exclusive borrow of the map excludes other access.
                        let anchor = unsafe { &mut *anchor.as_ptr() };
                        current.next = anchor.next;
                        anchor.next = Some(entry);
                    }
                }
            }
            self.head = head;
        }
    }

    impl<K, V, P> Drop for UnorderedMap<K, V, P> {
        fn drop(&mut self) {
            let chain = self.head.take();
            // SAFETY: new() recorded the key type's STORES_HASH, so the records
            // are WithHash exactly when stores_hash is set; the chain is this
            // map's, and nothing reaches it once the head is taken. The bucket
            // array is released afterwards, with its field.
            unsafe {
                if self.stores_hash {
                    release_chain::<WithHash<K, V>, _, _>(chain);
                } else {
                    release_chain::<Entry<K, V>, _, _>(chain);
                }
            }
        }
    }
}
