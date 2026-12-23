//! The type table's working storage: the interners' hash indexes, a
//! substitution's memo and a list being rebuilt.

use super::{TyId, TyKind};
use crate::names::{FxHasher, FxMap};
use std::hash::Hasher;

#[inline(always)]
fn mix64(a: u64, b: u64) -> u64 {
    const K: u64 = 0xf135_7aea_2e62_a9c5;
    let h = a.wrapping_mul(K).wrapping_add(b).wrapping_mul(K);
    h ^ (h >> 32)
}

#[inline(always)]
fn mix64_3(a: u64, b: u64, c: u64) -> u64 {
    const K: u64 = 0xf135_7aea_2e62_a9c5;
    let h = a
        .wrapping_mul(K)
        .wrapping_add(b)
        .wrapping_mul(K)
        .wrapping_add(c)
        .wrapping_mul(K);
    h ^ (h >> 32)
}

/// The hash of type kind `kind`, packing fields directly into 64-bit words.
#[inline(always)]
pub(super) fn kind_hash(kind: &TyKind) -> u64 {
    match *kind {
        TyKind::Never => mix64(0, 0),
        TyKind::Tuple(l) => mix64(1 | (u64::from(l.0) << 32), 0),
        TyKind::Prim(p) => mix64(2 | (u64::from(p) << 32), 0),
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => mix64(
            3 | (u64::from(elem) << 32),
            u64::from(len_lo) | (u64::from(len_hi) << 32),
        ),
        TyKind::Slice(e) => mix64(4 | (u64::from(e) << 32), 0),
        TyKind::Pointer { mutable, pointee } => mix64(
            5 | (u64::from(mutable) << 8) | (u64::from(pointee) << 32),
            0,
        ),
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => mix64(
            6 | (u64::from(mutable) << 8) | (u64::from(region.bits()) << 32),
            u64::from(referent),
        ),
        TyKind::Function {
            binders,
            is_unsafe,
            c_abi,
            params,
            result,
        } => mix64(
            7 | (u64::from(is_unsafe) << 8)
                | (u64::from(c_abi as u8) << 16)
                | (u64::from(binders) << 32),
            u64::from(params.0) | (u64::from(result) << 32),
        ),
        TyKind::FnItem {
            def,
            sig,
            args,
            targs,
        } => mix64_3(
            8 | (u64::from(def) << 32),
            u64::from(sig) | (u64::from(args.0) << 32),
            u64::from(targs.0),
        ),
        TyKind::Adt { def, args, targs } => mix64(
            9 | (u64::from(def) << 32),
            u64::from(args.0) | (u64::from(targs.0) << 32),
        ),
        TyKind::Param { def, index } => mix64(10 | (u64::from(def) << 32), u64::from(index)),
        TyKind::ConstParam { def, index, ty } => mix64(
            11 | (u64::from(def) << 32),
            u64::from(index) | (u64::from(ty) << 32),
        ),
        TyKind::ConstValue { ty, value } => mix64(12 | (u64::from(ty) << 32), u64::from(value)),
        TyKind::ArrayN { elem, len } => mix64(13 | (u64::from(elem) << 32), u64::from(len)),
        TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } => mix64_3(
            14 | (u64::from(def) << 32),
            u64::from(owner) | (u64::from(args.0) << 32),
            u64::from(targs.0),
        ),
        TyKind::Opaque { id, args, targs } => mix64(
            15 | (u64::from(id) << 32),
            u64::from(args.0) | (u64::from(targs.0) << 32),
        ),
        TyKind::Closure { id, args, targs } => mix64(
            16 | (u64::from(id) << 32),
            u64::from(args.0) | (u64::from(targs.0) << 32),
        ),
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        } => mix64_3(
            17 | (u64::from(shape.0) << 32),
            u64::from(args.0) | (u64::from(targs.0) << 32),
            u64::from(region.bits()),
        ),
        TyKind::Foreign { def } => mix64(18 | (u64::from(def) << 32), 0),
        TyKind::Pattern { base, pat } => mix64(19 | (u64::from(base) << 32), u64::from(pat)),
    }
}

/// The hash of type list `items`, a word at a time.
#[inline(always)]
pub(super) fn list_hash(items: &[u32]) -> u64 {
    let mut hasher = FxHasher::default();
    hasher.write_usize(items.len());
    for &item in items {
        hasher.write_u32(item);
    }
    hasher.finish()
}

/// Interned ids by the hash of what they name: open addressing over
/// `HASH:32 ID+1:32` words with linear probing. What an id names stays
/// in its owner's table alone, and a probe compares the hash word before
/// the owner compares the value.
#[derive(Default)]
pub(super) struct IdTable {
    slots: Vec<u64>,
    len: usize,
}

impl IdTable {
    fn word(hash: u64, id: u32) -> u64 {
        hash >> 32 << 32 | u64::from(id + 1)
    }

    /// The slot a word's hash starts probing at: its upper bits.
    fn home(&self, word: u64) -> usize {
        (word >> (64 - self.slots.len().trailing_zeros())) as usize
    }

    /// The id of hash `hash` that `same` accepts.
    #[inline(always)]
    pub(super) fn find(&self, hash: u64, mut same: impl FnMut(u32) -> bool) -> Option<u32> {
        let len = self.slots.len();
        if len == 0 {
            return None;
        }
        let mask = len - 1;
        let tag = hash & !0xffff_ffffu64;
        let mut at = (hash >> (64 - len.trailing_zeros())) as usize;
        loop {
            let slot = self.slots[at];
            if slot == 0 {
                return None;
            }
            if (slot & !0xffff_ffffu64) == tag && same(slot as u32 - 1) {
                return Some(slot as u32 - 1);
            }
            at = (at + 1) & mask;
        }
    }

    /// Adds `id`, absent so far, under `hash`.
    pub(super) fn insert(&mut self, hash: u64, id: u32) {
        if (self.len + 1) * 4 > self.slots.len() * 3 {
            let size = (self.slots.len() * 2).max(64);
            let old = std::mem::replace(&mut self.slots, vec![0; size]);
            for word in old {
                if word != 0 {
                    self.place(word);
                }
            }
        }
        self.place(IdTable::word(hash, id));
        self.len += 1;
    }

    fn place(&mut self, word: u64) {
        let mask = self.slots.len() - 1;
        let mut at = self.home(word);
        while self.slots[at] != 0 {
            at = (at + 1) & mask;
        }
        self.slots[at] = word;
    }

    /// Removes `id` of hash `hash`, if present: the words after it that
    /// probed past its slot move back, so no probe meets a gap.
    pub(super) fn remove(&mut self, hash: u64, id: u32) {
        if self.slots.is_empty() {
            return;
        }
        let mask = self.slots.len() - 1;
        let word = IdTable::word(hash, id);
        let mut gap = self.home(word);
        while self.slots[gap] != word {
            if self.slots[gap] == 0 {
                return;
            }
            gap = (gap + 1) & mask;
        }
        let mut at = gap;
        loop {
            at = (at + 1) & mask;
            let next = self.slots[at];
            if next == 0 {
                break;
            }
            // A word whose home lies after the gap and up to its slot
            // stays; any other is reached through the gap.
            let home = self.home(next);
            let stays = match gap <= at {
                true => gap < home && home <= at,
                false => gap < home || home <= at,
            };
            if !stays {
                self.slots[gap] = next;
                gap = at;
            }
        }
        self.slots[gap] = 0;
        self.len -= 1;
    }
}

/// A substitution's parts done, by type and depth: up to 4 inline in a
/// compact enum (56 bytes, zero `FxMap` init/drop for common small
/// substitutions), spilling into a hash map when larger.
pub(super) enum Done {
    Small {
        len: u8,
        slots: [((TyId, u32), TyId); 4],
    },
    Large(FxMap<(TyId, u32), TyId>),
}

impl Default for Done {
    #[inline]
    fn default() -> Self {
        Done::Small {
            len: 0,
            slots: [((0, 0), 0); 4],
        }
    }
}

impl Done {
    #[inline]
    pub(super) fn get(&self, key: (TyId, u32)) -> Option<TyId> {
        match self {
            Done::Small { len, slots } => {
                for &(known, done) in &slots[..*len as usize] {
                    if known == key {
                        return Some(done);
                    }
                }
                None
            }
            Done::Large(map) => map.get(&key).copied(),
        }
    }

    #[inline]
    fn clear(&mut self) {
        match self {
            Done::Small { len, .. } => *len = 0,
            Done::Large(map) => map.clear(),
        }
    }

    #[inline]
    pub(super) fn insert(&mut self, key: (TyId, u32), done: TyId) {
        match self {
            Done::Small { len, slots } if (*len as usize) < slots.len() => {
                slots[*len as usize] = (key, done);
                *len += 1;
            }
            Done::Small { .. } => self.spill_and_insert(key, done),
            Done::Large(map) => {
                map.insert(key, done);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn spill_and_insert(&mut self, key: (TyId, u32), done: TyId) {
        let Done::Small { len, slots } = *self else {
            unreachable!();
        };
        let mut map = FxMap::with_capacity_and_hasher(16, Default::default());
        for &(k, v) in &slots[..len as usize] {
            map.insert(k, v);
        }
        map.insert(key, done);
        *self = Done::Large(map);
    }
}

/// The items of a type list being rebuilt: inline when short (up to 8).
pub(in crate::types) enum Items {
    Small { len: u8, buf: [TyId; 8] },
    Large(Vec<TyId>),
}

impl Items {
    #[inline]
    pub(in crate::types) fn of(items: &[TyId]) -> Items {
        if items.len() <= 8 {
            let mut buf = [0; 8];
            buf[..items.len()].copy_from_slice(items);
            Items::Small {
                len: items.len() as u8,
                buf,
            }
        } else {
            Items::Large(items.to_vec())
        }
    }

    #[inline]
    pub(in crate::types) fn as_slice(&self) -> &[TyId] {
        match self {
            Items::Small { len, buf } => &buf[..*len as usize],
            Items::Large(long) => long,
        }
    }

    #[inline]
    pub(in crate::types) fn as_mut_slice(&mut self) -> &mut [TyId] {
        match self {
            Items::Small { len, buf } => &mut buf[..*len as usize],
            Items::Large(long) => long,
        }
    }
}

/// The parts of one substitution done, kept across the types it is
/// applied to ([`super::Types::subst_kept`]): the types of one body
/// share most of their parts.
#[derive(Default)]
pub struct Kept(super::Memo);

impl Kept {
    /// Forgets the parts: the substitution's arguments change.
    pub fn clear(&mut self) {
        self.0.done.clear();
    }
}

impl super::Types {
    /// [`super::Types::subst`] of `ty` with the parts `kept` holds; the
    /// caller clears `kept` when `s` changes, and applies it where no
    /// rollback forgets a type it made.
    pub fn subst_kept(&mut self, ty: TyId, s: super::Subst<'_>, kept: &mut Kept) -> TyId {
        self.subst_at(ty, s, 0, &mut kept.0)
    }
}
