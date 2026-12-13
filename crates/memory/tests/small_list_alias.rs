use std::ptr;
use urc_memory::scratch_list_h::SmallList;

#[test]
fn inline_elements_remain_live_across_growth() {
    let mut list = SmallList::<u64, 1>::new();
    let owner = ptr::addr_of_mut!(list);
    let value = 5;
    // SAFETY: one stationary owner, accessed only through its common raw origin.
    // Retained inline storage remains live across growth; no reference overlaps
    // any mutation, and every demanded u64 has been initialized. Heap pointers
    // are acquired again after growth; only the inline pointer is retained.
    unsafe {
        SmallList::push_back(owner, ptr::addr_of!(value)).unwrap();
        let inline = SmallList::data(owner);
        SmallList::push_back(owner, inline).unwrap();
        assert_eq!(*inline, 5);
        assert_eq!(*SmallList::index_const(owner, 0), 5);
        assert_eq!(*SmallList::index_const(owner, 1), 5);
        SmallList::resize(owner, 5, inline).unwrap();
        *inline = 9;
        for index in 0..5 {
            assert_eq!(*SmallList::index_const(owner, index), 5);
        }
        SmallList::push_back(owner, inline).unwrap();
        assert_eq!(*SmallList::index_const(owner, 5), 9);
        assert_eq!(*inline, 9);
    }
}

#[test]
fn allocator_metadata_does_not_enlarge_a_four_pointer_list_past_seven_words() {
    assert!(std::mem::size_of::<SmallList<*const u8, 4>>() <= 7 * std::mem::size_of::<usize>());
}

#[test]
fn retained_initialized_slot_can_assign_itself_after_pop() {
    let mut list = SmallList::<u64, 2>::new();
    let owner = ptr::addr_of_mut!(list);
    let first = 3;
    let last = 7;
    // SAFETY: one stationary owner and common raw origin. Both inline slots
    // are initialized before a pointer is retained. Trivial pop/clear change
    // only logical size, so the original inline objects remain alive; the
    // source C++ assignment permits a retained slot to be its own destination.
    unsafe {
        SmallList::push_back(owner, ptr::addr_of!(first)).unwrap();
        SmallList::push_back(owner, ptr::addr_of!(last)).unwrap();
        let retained = SmallList::index(owner, 1);
        SmallList::pop_back(owner);
        SmallList::push_back(owner, retained).unwrap();
        SmallList::pop_back(owner);
        SmallList::resize(owner, 2, retained).unwrap();
        SmallList::clear(owner);
        assert_eq!(*retained, 7);
        assert_eq!(*SmallList::index_const(owner, 0), 3);
    }
}
