//! The arena's safe entry points: a handle taken from an exclusive borrow,
//! typed allocation of records and slices through it, and the owner-side
//! slice copy and placement that return raw identities. Each makes the
//! request its raw counterpart makes.
use std::cell::Cell;
use std::mem::MaybeUninit;
use urc_memory::arena_h::{Arena, ArenaRef};
use urc_memory::arena_link::Link;
use urc_memory::zeroed::Zeroed;
use urc_memory::{BadAlloc, CppDefault};

// A graph record as the semantic graph has them: state in Cells, neighbours
// in links, no lifetime parameter.
#[repr(C)]
struct Node {
    id: u32,
    visits: Cell<u32>,
    next: Link<Node>,
}
impl Zeroed for Node {
    const ZEROED: Self = Self {
        id: Zeroed::ZEROED,
        visits: Zeroed::ZEROED,
        next: Zeroed::ZEROED,
    };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Item {
    tag: u8,
    value: u64,
}
// C++ `struct Item { uint8_t tag = 3; uint64_t value; }`.
impl CppDefault for Item {
    fn cpp_default() -> MaybeUninit<Self> {
        let mut storage = MaybeUninit::<Self>::uninit();
        // SAFETY: a raw projection into fresh storage, written once.
        unsafe { (&raw mut (*storage.as_mut_ptr()).tag).write(3) };
        storage
    }
}

#[test]
fn a_borrowed_arena_lends_records_for_the_borrow() {
    let mut owner = Arena::new();
    let arena = ArenaRef::from_mut(&mut owner);
    let first = arena.alloc(Node::ZEROED).unwrap();
    let mut previous = first;
    // More than one 16 KiB block, so the slow path runs under the handle.
    for id in 1..3000u32 {
        let node = arena.alloc_mut(Node::ZEROED).unwrap();
        node.id = id;
        let node = &*node;
        // SAFETY: node lives in the arena for the handle's borrow, which
        // outlives every link read below, and changes through Cells only.
        unsafe { previous.next.set(node) };
        previous = node;
    }
    let mut count = 0;
    let mut cursor = Some(first);
    while let Some(node) = cursor {
        assert_eq!(node.id, count);
        node.visits.set(node.visits.get() + 1);
        count += 1;
        cursor = node.next.get();
    }
    assert_eq!(count, 3000);
    assert_eq!(first.visits.get(), 1);
    assert!(arena.bytes_reserved() > 16 * 1024);
    // The borrow has ended: the owner is usable again and frees its blocks.
    assert!(owner.bytes_reserved() > 16 * 1024);
}

#[test]
fn slices_are_copied_filled_and_built_in_place() {
    let mut owner = Arena::new();
    let arena = ArenaRef::from_mut(&mut owner);

    let source = [Item { tag: 1, value: 10 }, Item { tag: 2, value: 20 }];
    let copy = arena.copy_slice_mut(&source).unwrap();
    copy[1].value = 21;
    assert_eq!(source[1].value, 20);
    assert_eq!(copy[1], Item { tag: 2, value: 21 });
    assert!(arena.copy_slice_mut::<Item>(&[]).unwrap().is_empty());

    let filled = arena.alloc_slice_fill(5, 7u16).unwrap();
    assert_eq!(*filled, [7; 5]);
    filled[0] = 1;

    // The element may itself allocate from the arena it is stored in.
    let rows = arena
        .alloc_slice_with(4, |i| {
            arena.alloc_slice_fill(i, i as u32).unwrap() as &[u32]
        })
        .unwrap();
    assert_eq!(rows.len(), 4);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), i);
        assert!(row.iter().all(|&value| value == i as u32));
    }
    assert!(arena.alloc_slice_with(0, |_| 0u64).unwrap().is_empty());

    // Uninitialized slots are written, then read.
    let slots = arena.allocate_array_uninit::<u64>(3).unwrap();
    assert_eq!(slots.len(), 3);
    for (i, slot) in slots.iter_mut().enumerate() {
        slot.write(i as u64 * 5);
    }
    {
        // SAFETY: the loop above initialized all three slots.
        let hoisted = unsafe { slots[2].assume_init() };
        assert_eq!(hoisted, 10)
    };

    // allocate_array runs the member initializers and nothing else.
    let items = arena.allocate_array::<Item>(2).unwrap();
    assert_eq!(items.len(), 2);
    for item in items.iter_mut() {
        {
            // SAFETY: cpp_default wrote tag; a raw projection reads that member
            // alone.
            let hoisted = unsafe { (&raw const (*item.as_ptr()).tag).read() };
            assert_eq!(hoisted, 3)
        };
        item.write(Item { tag: 9, value: 1 });
    }

    assert_eq!(*filled, [1, 7, 7, 7, 7]);
    assert_eq!(copy[0], source[0]);
}

#[test]
fn a_failing_element_ends_the_build() {
    #[derive(Debug, PartialEq)]
    enum Failure {
        Allocation,
        Element(usize),
    }
    impl From<BadAlloc> for Failure {
        fn from(_: BadAlloc) -> Self {
            Failure::Allocation
        }
    }
    let mut owner = Arena::new();
    let arena = ArenaRef::from_mut(&mut owner);
    let mut calls = 0;
    let built = arena.try_alloc_slice_with(6, |i| {
        calls += 1;
        if i == 4 {
            Err(Failure::Element(i))
        } else {
            Ok(i as u32)
        }
    });
    assert_eq!(built, Err(Failure::Element(4)));
    assert_eq!(calls, 5);
    let built = arena.try_alloc_slice_with(3, |i| Ok::<_, Failure>(i as u32 + 1));
    assert_eq!(*built.unwrap(), [1, 2, 3]);
    // A request whose size overflows fails before any element is computed.
    let none = arena.try_alloc_slice_with(usize::MAX, |_| -> Result<u64, Failure> {
        unreachable!("no storage, so no element")
    });
    assert_eq!(none, Err(Failure::Allocation));
    assert_eq!(
        arena.allocate_array_uninit::<u64>(usize::MAX / 4).err(),
        Some(BadAlloc)
    );
}

// Equal offsets between consecutive allocations show equal requests: the
// typed and slice forms against the raw calls they replace.
#[test]
fn safe_forms_make_the_raw_requests() {
    let mut raw = Arena::new();
    let mut typed_owner = Arena::new();
    let mut placed = Arena::new();
    let typed = ArenaRef::from_mut(&mut typed_owner);
    let raw_base = raw.allocate(1, 1).unwrap().addr();
    let typed_base = typed.allocate(1, 1).unwrap().addr();
    let placed_base = placed.allocate(1, 1).unwrap().addr();
    let items = [Item { tag: 0, value: 0 }; 3];
    // Sixty rounds stay inside each arena's first block, where offsets from
    // the first allocation are comparable.
    for round in 0..60usize {
        let count = round % 5;
        // copy_array(source, count)
        // SAFETY: items is readable for count <= 3 elements.
        let a = unsafe { raw.copy_array(items.as_ptr(), count.min(3)).unwrap() }.addr();
        let b = typed
            .copy_slice_mut(&items[..count.min(3)])
            .unwrap()
            .as_ptr()
            .addr();
        let c = placed.copy_elements(&items[..count.min(3)]).unwrap().addr();
        assert_eq!(a - raw_base, b - typed_base);
        assert_eq!(a - raw_base, c - placed_base);
        // allocate_array<T>(count)
        let a = raw.allocate_array::<u16>(count).unwrap().addr();
        let b = typed.alloc_slice_fill(count, 0u16).unwrap().as_ptr().addr();
        let c = placed.allocate_array::<u16>(count).unwrap().addr();
        assert_eq!(a - raw_base, b - typed_base);
        assert_eq!(a - raw_base, c - placed_base);
        let a = raw.allocate_array::<Item>(count).unwrap().addr();
        let b = typed.allocate_array::<Item>(count).unwrap().as_ptr().addr();
        let c = placed.allocate_array::<Item>(count).unwrap().addr();
        assert_eq!(a - raw_base, b - typed_base);
        assert_eq!(a - raw_base, c - placed_base);
        let a = raw.allocate_array::<u64>(count).unwrap().addr();
        let b = typed
            .allocate_array_uninit::<u64>(count)
            .unwrap()
            .as_ptr()
            .addr();
        let c = placed.allocate_array::<u64>(count).unwrap().addr();
        assert_eq!(a - raw_base, b - typed_base);
        assert_eq!(a - raw_base, c - placed_base);
        // new (allocate(sizeof(T), alignof(T))) T(value)
        let a = raw
            .allocate(size_of::<Item>(), align_of::<Item>())
            .unwrap()
            .addr();
        let b = std::ptr::from_mut(typed.alloc_mut(items[0]).unwrap()).addr();
        let c = placed.place(items[0]).unwrap().addr();
        assert_eq!(a - raw_base, b - typed_base);
        assert_eq!(a - raw_base, c - placed_base);
        raw.allocate(round % 3, 1).unwrap();
        typed.allocate(round % 3, 1).unwrap();
        placed.allocate(round % 3, 1).unwrap();
    }
    assert_eq!(raw.bytes_reserved(), 16 * 1024);
    assert_eq!(raw.bytes_reserved(), typed.bytes_reserved());
    assert_eq!(raw.bytes_reserved(), placed.bytes_reserved());
}

#[test]
fn owner_side_copies_return_raw_identities() {
    let mut arena = Arena::new();
    let words = arena.copy_elements(&[3u32, 4, 5]).unwrap();
    let none = arena.copy_elements::<u64>(&[]).unwrap();
    let node = arena
        .place(Node {
            id: 8,
            visits: Cell::new(2),
            next: Link::null(),
        })
        .unwrap();
    assert!(!none.is_null());
    assert_eq!(none.addr() % align_of::<u64>(), 0);
    // SAFETY: the arena is live and not rewound; words addresses the three
    // copied elements and node the placed record, and nothing else reads or
    // writes them here.
    unsafe {
        assert_eq!(std::slice::from_raw_parts(words, 3), &[3, 4, 5]);
        *words.add(1) = 40;
        assert_eq!(*words.add(1), 40);
        (*node).visits.set((*node).visits.get() + 1);
        assert_eq!(((*node).id, (*node).visits.get()), (8, 3));
        assert!((*node).next.is_null());
    }
}

// A handle's records end with its borrow; the owner may then rewind to a
// mark the handle took and lend the storage again.
#[test]
fn the_owner_rewinds_after_the_handle_ends() {
    let mut owner = Arena::new();
    let (mark, kept) = {
        let arena = ArenaRef::from_mut(&mut owner);
        let kept = *arena.alloc(11u32).unwrap();
        let mark = arena.mark();
        for i in 0..5000u32 {
            arena.alloc(i).unwrap();
        }
        (mark, kept)
    };
    let grown = owner.bytes_reserved();
    // SAFETY: mark comes from this arena, which has not been rewound since,
    // and no record allocated after it is used again.
    unsafe { owner.rewind(&mark) };
    assert!(owner.bytes_reserved() < grown);
    let arena = ArenaRef::from_mut(&mut owner);
    let again = arena.alloc_slice_with(100, |i| i as u32).unwrap();
    assert_eq!(again[99], 99);
    assert_eq!(kept, 11);
}
