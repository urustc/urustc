use std::cell::Cell;
use urc_memory::arena_h::{Arena, ArenaRef};

#[repr(C, align(8))]
struct Record {
    value: u32,
    link: Cell<Option<&'static u8>>,
    flag: Cell<u8>,
}

#[test]
fn typed_records_survive_later_allocations_and_block_growth() {
    let mut owner = Arena::new();
    let raw: *mut Arena = &raw mut owner;
    // SAFETY: owner stays at this address, is neither rewound nor dropped
    // before the records' last use, and is reached only through raw while
    // the handle is used.
    let arena = unsafe { ArenaRef::new(raw) };
    let first = arena.alloc(7u64).unwrap();
    let mut records = Vec::new();
    // More than one 16 KiB block, so allocate_slow runs several times.
    for i in 0..3000u32 {
        let slot = arena.allocate_uninit::<Record>().unwrap();
        let record = slot.write(Record {
            value: i,
            link: Cell::new(None),
            flag: Cell::new(0),
        });
        record.flag.set(1);
        records.push(&*record);
        // Raw requests by the owner's other users interleave with typed ones.
        // SAFETY: the arena is live; this exclusive borrow ends with the call
        // and overlaps no handle call.
        unsafe { (*raw).allocate(3, 1).unwrap() };
    }
    {
        // SAFETY: as above; a shared borrow for one read between handle calls.
        let hoisted = unsafe { (*raw).bytes_reserved() };
        assert!(hoisted > 16 * 1024)
    };
    for (i, record) in records.iter().enumerate() {
        assert_eq!(record.value, i as u32);
        assert_eq!(record.flag.get(), 1);
        assert!(record.link.get().is_none());
        assert_eq!(std::ptr::from_ref(*record).addr() % 8, 0);
    }
    assert_eq!(*first, 7);
}

// The typed path makes the same request as allocate_array::<T>(1): equal
// offsets between consecutive allocations of mixed sizes and alignments.
#[test]
fn typed_requests_match_allocate_array() {
    let mut raw = Arena::new();
    let mut owner = Arena::new();
    let typed = ArenaRef::from_mut(&mut owner);
    let raw_base = raw.allocate(1, 1).unwrap().addr();
    let typed_base = typed.allocate(1, 1).unwrap().addr();
    for round in 0..200 {
        let a = raw.allocate_array::<u16>(1).unwrap().addr();
        let b = std::ptr::from_ref(typed.alloc(round as u16).unwrap()).addr();
        assert_eq!(a.wrapping_sub(raw_base), b.wrapping_sub(typed_base));
        let a = raw.allocate_array::<u64>(1).unwrap().addr();
        let b = std::ptr::from_mut(typed.allocate_uninit::<u64>().unwrap().write(1)).addr();
        assert_eq!(a.wrapping_sub(raw_base), b.wrapping_sub(typed_base));
        let a = raw.allocate(5, 1).unwrap().addr();
        let b = typed.copy_terminated(b"abcd").unwrap().as_ptr().addr();
        assert_eq!(a.wrapping_sub(raw_base), b.wrapping_sub(typed_base));
        let a = raw.allocate_array::<u32>(3).unwrap().addr();
        let b = typed.copy_slice(&[1u32, 2, 3]).unwrap().as_ptr().addr();
        assert_eq!(a.wrapping_sub(raw_base), b.wrapping_sub(typed_base));
    }
    let reserved = raw.bytes_reserved();
    assert_eq!(reserved, typed.bytes_reserved());
}

#[test]
fn copies_hold_their_contents() {
    let mut owner = Arena::new();
    let arena = ArenaRef::from_mut(&mut owner);
    let text = arena.copy_terminated(b"spelling").unwrap();
    let empty = arena.copy_terminated(b"").unwrap();
    let words = arena.copy_slice(&[1u32, 2, 3]).unwrap();
    let none = arena.copy_slice::<u64>(&[]).unwrap();
    assert_eq!(text, b"spelling\0");
    assert_eq!(empty, b"\0");
    assert_eq!(words, &[1, 2, 3]);
    assert!(none.is_empty());
    let c = std::ffi::CStr::from_bytes_with_nul(text).unwrap();
    assert_eq!(c.as_ptr(), text.as_ptr().cast());
    assert_eq!(c.to_bytes(), b"spelling");
}

#[test]
fn rewind_after_typed_records_end() {
    let mut owner = Arena::new();
    let mark;
    let kept;
    {
        let arena = ArenaRef::from_mut(&mut owner);
        kept = *arena.alloc(11u32).unwrap();
        mark = arena.mark();
        for i in 0..5000u32 {
            arena.alloc(i).unwrap();
        }
    }
    // SAFETY: mark comes from this arena and no record allocated after it
    // is used again.
    unsafe { owner.rewind(&mark) };
    let again = ArenaRef::from_mut(&mut owner).alloc(12u32).unwrap();
    assert_eq!(*again, 12);
    assert_eq!(kept, 11);
}
