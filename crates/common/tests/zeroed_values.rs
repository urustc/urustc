//! `Zeroed::ZEROED` is the value a C++ memset of the record leaves: for
//! records without padding, the same bytes as `mem::zeroed()`. Those byte
//! checks are urc-memory's `tests/zeroed_bytes.rs`; these read the members.
use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ptr::NonNull;
use urc_common::compat::arena_link::Link;
use urc_common::compat::arena_slice::Slice;
use urc_common::compat::reentrant::Slot;
use urc_common::compat::zeroed::{Zeroed, zeroed};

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
    member: Slot<u32>,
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
fn a_record_of_zeroed_members_reads_zero() {
    let record = Record::ZEROED;
    assert_eq!(record.count, 0);
    assert!(record.target.is_null());
    assert!(record.link.is_null());
    assert!(record.parent.is_none());
    assert!(record.owner.is_none());
    assert_eq!(record.visits.get(), 0);
    assert_eq!(record.member.get(), 0);
    assert_eq!(record.words, [0, 0]);
    assert_eq!(record.ratio.to_bits(), 0);
    assert_eq!(record.kinds, [Kind(0); 3]);
    assert!(!record.flag);
}

#[test]
fn scalars_pointers_and_arrays_are_zero() {
    assert_eq!(zeroed::<u8>(), 0);
    assert_eq!(zeroed::<i64>(), 0);
    assert_eq!(zeroed::<u128>(), 0);
    assert_eq!(zeroed::<usize>(), 0);
    assert_eq!(zeroed::<f64>().to_bits(), 0);
    assert_eq!(zeroed::<char>(), '\0');
    assert!(!zeroed::<bool>());
    assert!(zeroed::<*const u32>().is_null());
    assert!(zeroed::<*mut Record>().is_null());
    assert_eq!(zeroed::<[[u32; 3]; 2]>(), [[0; 3]; 2]);
    let name: Option<&mut u8> = zeroed();
    assert!(name.is_none());
    assert!(zeroed::<Option<&u8>>().is_none());
    let slice: Slice<u64> = zeroed();
    assert!(slice.as_ptr().is_null());
    assert_eq!(slice.len(), 0);
    assert!(slice.empty());
}

// A zeroed local whose members are then set, and a constant used twice: each
// use is a fresh value, so one record's Cell does not leak into the next.
#[test]
fn each_use_is_a_fresh_value() {
    let mut first: Record = zeroed();
    first.count = 5;
    first.visits.set(9);
    first.words[1] = 3;
    let second = Record::ZEROED;
    assert_eq!((first.count, first.visits.get(), first.words[1]), (5, 9, 3));
    assert_eq!(
        (second.count, second.visits.get(), second.words[1]),
        (0, 0, 0)
    );
}
