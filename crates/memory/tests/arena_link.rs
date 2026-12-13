use std::cell::Cell;
use urc_memory::arena_h::{Arena, ArenaRef};
use urc_memory::arena_link::Link;

#[repr(C)]
struct Node {
    value: Cell<u32>,
    next: Link<Node>,
    parent: Link<Node>,
}

#[test]
fn links_lend_arena_records_for_the_holder_borrow() {
    assert_eq!(size_of::<Link<Node>>(), size_of::<*mut Node>());
    let mut owner = Arena::new();
    let arena = ArenaRef::from_mut(&mut owner);
    let node = |value: u32, parent: Link<Node>| Node {
        value: Cell::new(value),
        next: Link::null(),
        parent,
    };
    // SAFETY: every link targets a record in this arena, which outlives
    // the link, or is null. No reference read from a link survives a write
    // through its raw slot.
    let root = unsafe {
        let root = arena.alloc(node(0, Link::null())).unwrap();
        assert!(root.next.get().is_none());
        assert!(root.parent.is_null());
        let mut last: &Node = root;
        for i in 1..200u32 {
            let made = arena.alloc(node(i, Link::new(root))).unwrap();
            last.next.set(made);
            last = made;
        }
        root
    };
    // Walk through shared references while a Cell of a reached record changes.
    let mut count = 0;
    let mut at = Some(root);
    while let Some(record) = at {
        assert_eq!(record.value.get(), count);
        if let Some(parent) = record.parent.get() {
            parent.value.set(parent.value.get());
            assert!(std::ptr::eq(parent, root));
        }
        count += 1;
        at = record.next.get();
    }
    assert_eq!(count, 200);
    // Writing through the member address is set by another name.
    let slot = root.next.as_ptr();
    // SAFETY: the target is null; no reference read from the link is in use.
    unsafe { slot.write(std::ptr::null_mut()) };
    assert!(root.next.get().is_none());
}

#[test]
fn a_stack_target_is_held_only_until_the_link_is_set_again() {
    let mut owner = Arena::new();
    let local = Node {
        value: Cell::new(9),
        next: Link::null(),
        parent: Link::null(),
    };
    let arena = ArenaRef::from_mut(&mut owner);
    // SAFETY: the link is cleared before local goes out of scope, and no
    // reference read from it survives the clearing.
    unsafe {
        let holder = arena
            .alloc(Node {
                value: Cell::new(1),
                next: Link::null(),
                parent: Link::null(),
            })
            .unwrap();
        holder.next.set(&local);
        assert_eq!(holder.next.get().unwrap().value.get(), 9);
        holder.next.set(std::ptr::null());
        assert!(holder.next.get().is_none());
    }
}
