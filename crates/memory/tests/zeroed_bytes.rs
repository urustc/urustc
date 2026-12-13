//! The byte-level half of the compiler crate's `tests/zeroed_values.rs`:
//! `Zeroed::ZEROED` is the value a C++ memset of the record leaves, so for
//! records without padding it is the same bytes as `mem::zeroed()`. The
//! members are this crate's types; the compiler's reentrant `Slot<T>` is a
//! transparent `StorageSlot<T>` whose zero value is
//! `StorageSlot::new(T::ZEROED)`, mirrored here by `Member`.
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
use urc_memory::arena_link::Link;
use urc_memory::storage_slot::StorageSlot;
use urc_memory::zeroed::{Zeroed, zeroed};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind(u8);
impl Zeroed for Kind {
    const ZEROED: Self = Self(0);
}

#[repr(C)]
#[derive(Clone, Copy)]
union Payload {
    bits: u64,
    target: *const u8,
}
impl Zeroed for Payload {
    const ZEROED: Self = Self { bits: 0 };
}

/// The compiler crate's `Slot<u32>`.
#[repr(transparent)]
struct Member(StorageSlot<u32>);
impl Zeroed for Member {
    const ZEROED: Self = Self(StorageSlot::new(u32::ZEROED));
}

// 72 bytes with no padding, so every byte of the value is defined.
#[repr(C)]
struct Record {
    count: u64,
    target: *const Record,
    link: Link<Record>,
    parent: Option<&'static Record>,
    owner: Option<NonNull<Record>>,
    payload: Payload,
    visits: Cell<u32>,
    member: Member,
    words: [u16; 2],
    ratio: f32,
    kinds: [Kind; 3],
    flag: bool,
    scratch: MaybeUninit<[u8; 4]>,
    marker: PhantomData<String>,
}
impl Zeroed for Record {
    const ZEROED: Self = Self {
        count: Zeroed::ZEROED,
        target: Zeroed::ZEROED,
        link: Zeroed::ZEROED,
        parent: Zeroed::ZEROED,
        owner: Zeroed::ZEROED,
        payload: Zeroed::ZEROED,
        visits: Zeroed::ZEROED,
        member: Zeroed::ZEROED,
        words: Zeroed::ZEROED,
        ratio: Zeroed::ZEROED,
        kinds: Zeroed::ZEROED,
        flag: Zeroed::ZEROED,
        scratch: Zeroed::ZEROED,
        marker: Zeroed::ZEROED,
    };
}
const _: () = assert!(size_of::<Record>() == 72);

#[test]
fn a_record_of_zeroed_members_is_all_zero_bytes() {
    let record = Record::ZEROED;
    assert_eq!(record.count, 0);
    assert!(record.target.is_null());
    assert!(record.link.is_null());
    assert!(record.parent.is_none());
    assert!(record.owner.is_none());
    assert_eq!(record.visits.get(), 0);
    assert_eq!(record.member.0.get(), 0);
    assert_eq!(record.words, [0, 0]);
    assert_eq!(record.ratio.to_bits(), 0);
    assert_eq!(record.kinds, [Kind(0); 3]);
    assert!(!record.flag);
    // SAFETY: Record is repr(C) without padding and every member, the
    // MaybeUninit scratch included, was built from zero bytes, so all 72
    // bytes are initialized.
    let bytes = unsafe { std::mem::transmute::<Record, [u8; 72]>(record) };
    assert_eq!(bytes, [0; 72]);
}

#[test]
fn none_of_a_reference_is_the_null_pointer() {
    // None of a reference is the null pointer, as a zeroed C++ member is.
    // SAFETY: Option<&u8> and usize have the same size, and any pointer
    // value, null included, is a valid usize.
    let bits = unsafe { std::mem::transmute::<Option<&u8>, usize>(zeroed()) };
    assert_eq!(bits, 0);
}
