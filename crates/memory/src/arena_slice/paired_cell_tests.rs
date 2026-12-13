use super::*;
use crate::arena_h::Arena;
use crate::node::OptIdent;
use crate::scratch_list_h::{ScratchStack, SmallList};

#[test]
fn paired_opt_child_list_and_noncopy_scratch_pass_miri() {
    let mut e1 = 10u32;
    let mut e2 = 20u32;
    let mut elems = [&raw mut e1, &raw mut e2];
    let id1 = 100u64;
    // SAFETY: stack locals live through this test.
    let mut desigs = [unsafe { OptIdent::new(&id1) }, OptIdent::null()];
    let cell = PairedOptChildListCell::<u32, OptIdent<u64>>::empty();
    assert!(cell.designators_slice().is_none());
    // SAFETY: `elems` and `desigs` both have length 2 and live for this test.
    unsafe {
        cell.set_pair(
            Slice::from_raw_parts(elems.as_mut_ptr(), 2),
            desigs.as_mut_ptr(),
        );
    }
    assert_eq!(cell.elements_len(), 2);
    let ds = cell.designators_slice().unwrap();
    assert_eq!(ds[0].get().copied(), Some(100));
    assert!(ds[1].get().is_none());
    // SAFETY: `elems` has length 2 and lives for this test.
    unsafe { cell.set_elements_only(Slice::from_raw_parts(elems.as_mut_ptr(), 1)) };
    assert!(cell.designators_slice().is_none());

    let stack = ScratchStack::<OptIdent<u64>>::new();
    let mut arena = Arena::new();
    // SAFETY: the only frame of the stack.
    let moved = unsafe {
        stack.with_frame(|frame| {
            // SAFETY: `id1` lives for this test.
            frame.push(OptIdent::new(&id1)).unwrap();
            frame.push(OptIdent::null()).unwrap();
            // SAFETY: `arena` lives through this test.
            frame.take(&mut arena).unwrap()
        })
    };
    assert_eq!(moved.len(), 2);
    assert_eq!(moved.as_slice()[0].get().copied(), Some(100));
    assert!(moved.as_slice()[1].get().is_none());

    let mut sl = SmallList::<OptIdent<u64>, 2>::new();
    // SAFETY: `id1` lives for this test.
    sl.push(unsafe { OptIdent::new(&id1) }).unwrap();
    sl.push(OptIdent::null()).unwrap();
    // SAFETY: `id1` lives for this test.
    sl.push(unsafe { OptIdent::new(&id1) }).unwrap();
    // SAFETY: `arena` lives through this test.
    let moved2 = unsafe { sl.move_into_arena(&mut arena).unwrap() };
    assert_eq!(moved2.len(), 3);
    assert_eq!(moved2.as_slice()[2].get().copied(), Some(100));
}
