//! The safe readers of the AST's array handle `syntax::Slice`: the empty
//! value, a null-and-zero handle, iteration in both directions, `get` bounds
//! and `as_slice`. Run under Miri as well (see the slice lane's notes).
use std::cell::Cell;
use std::ptr::{self, NonNull};
use urc_memory::arena_slice::{OptChildListCell, Slice};
use urc_memory::zeroed::Zeroed;

fn assert_empty<T>(s: Slice<T>) {
    assert_eq!(s.len(), 0);
    assert!(s.empty());
    assert!(s.iter().next().is_none());
    assert!(s.iter().next_back().is_none());
    assert_eq!(s.iter().size_hint(), (0, Some(0)));
    assert_eq!(s.iter().len(), 0);
    assert_eq!((&s).into_iter().count(), 0);
    assert!(s.as_slice().is_empty());
    assert!(s.get(0).is_none());
    assert!(s.get(u32::MAX).is_none());
    assert_eq!(s.begin(), s.end());
}

#[test]
fn empty_values() {
    let none = Slice::<u64>::none();
    assert!(none.as_ptr().is_null());
    assert_empty(none);
    let zeroed: Slice<u64> = Zeroed::ZEROED;
    assert!(zeroed.as_ptr().is_null());
    assert_empty(zeroed);
    let mut visited = 0;
    for _ in &Slice::<u32>::none() {
        visited += 1;
    }
    assert_eq!(visited, 0);
}

#[test]
fn null_and_zero() {
    // SAFETY: size 0: the pointer may be null.
    let null = unsafe { Slice::<u64>::from_raw_parts(ptr::null_mut(), 0) };
    assert!(null.as_ptr().is_null());
    assert_empty(null);
    // SAFETY: size 0: the pointer may be anything, here dangling.
    let dangling = unsafe { Slice::<u64>::from_raw_parts(NonNull::dangling().as_ptr(), 0) };
    assert_empty(dangling);
    // A real array with a zero count reads nothing either.
    let mut storage = [7u64; 3];
    // SAFETY: size 0 over a live local array.
    let zero = unsafe { Slice::from_raw_parts(storage.as_mut_ptr(), 0) };
    assert_eq!(zero.as_ptr(), storage.as_mut_ptr());
    assert_empty(zero);
}

#[test]
fn iteration_both_ways() {
    let mut storage = [10u32, 11, 12, 13, 14];
    // SAFETY: five initialised elements of a local that outlives the handle
    // and is not written while it is read.
    let s = unsafe { Slice::from_raw_parts(storage.as_mut_ptr(), 5) };
    assert_eq!(s.len(), 5);
    assert!(!s.empty());
    assert_eq!(s.iter().copied().collect::<Vec<_>>(), [10, 11, 12, 13, 14]);
    assert_eq!(
        s.iter().rev().copied().collect::<Vec<_>>(),
        [14, 13, 12, 11, 10]
    );
    let mut seen = Vec::new();
    for x in &s {
        seen.push(*x);
    }
    assert_eq!(seen, [10, 11, 12, 13, 14]);

    // Both ends meet in the middle; the exact size follows each step.
    let mut it = s.iter();
    assert_eq!(it.len(), 5);
    assert_eq!(it.next(), Some(&10));
    assert_eq!(it.next_back(), Some(&14));
    assert_eq!(it.len(), 3);
    assert_eq!(it.size_hint(), (3, Some(3)));
    assert_eq!(it.next_back(), Some(&13));
    assert_eq!(it.next(), Some(&11));
    assert_eq!(it.next(), Some(&12));
    assert_eq!(it.len(), 0);
    assert_eq!(it.next(), None);
    assert_eq!(it.next_back(), None);
    assert_eq!(it.next(), None);

    // A copy of the handle reads the same elements, at the same time.
    let copy = s;
    let pairs: Vec<_> = s
        .iter()
        .zip(copy.iter().rev())
        .map(|(a, b)| a + b)
        .collect();
    assert_eq!(pairs, [24; 5]);
    let cloned = s.iter().clone();
    assert_eq!(cloned.count(), 5);
}

#[test]
fn get_bounds() {
    let mut storage = [1i64, -2, 3];
    // SAFETY: three initialised elements of a live local, not written while
    // the handle is read.
    let s = unsafe { Slice::from_raw_parts(storage.as_mut_ptr(), 3) };
    assert_eq!(s.get(0), Some(&1));
    assert_eq!(s.get(1), Some(&-2));
    assert_eq!(s.get(2), Some(&3));
    assert_eq!(s.get(3), None);
    assert_eq!(s.get(u32::MAX), None);
    assert_eq!(s.at(2), s.as_ptr().wrapping_add(2));
    assert_eq!(s.end(), s.as_ptr().wrapping_add(3));
}

#[test]
fn as_slice_and_sub_ranges() {
    let mut storage = [5u8, 6, 7, 8];
    let base = storage.as_mut_ptr();
    // SAFETY: four initialised elements of a live local.
    let s = unsafe { Slice::from_raw_parts(base, 4) };
    assert_eq!(s.as_slice(), &[5, 6, 7, 8]);
    // SAFETY: a shorter count over the same array.
    let head = unsafe { s.with_len(2) };
    assert_eq!(head.as_slice(), &[5, 6]);
    assert_eq!(head.as_ptr(), s.as_ptr());
    // SAFETY: the tail of the same array: one past the first element, three
    // elements.
    let tail = unsafe { Slice::from_raw_parts(s.as_ptr().add(1), s.len() - 1) };
    assert_eq!(tail.as_slice(), &[6, 7, 8]);
    assert_eq!(tail.iter().rev().copied().collect::<Vec<_>>(), [8, 7, 6]);
    // Raw writes while no reference from a safe reader is live, then read.
    // SAFETY: `base` is the local's own pointer; no reference is held.
    unsafe { *s.at(3) = 9 };
    assert_eq!(s.as_slice(), &[5, 6, 7, 9]);
}

#[test]
fn pointer_and_cell_elements() {
    let mut a = 1u32;
    let mut b = 2u32;
    let mut pointers = [ptr::addr_of_mut!(a), ptr::addr_of_mut!(b)];
    // SAFETY: two initialised pointers in a live local array.
    let s = unsafe { Slice::from_raw_parts(pointers.as_mut_ptr(), 2) };
    let read: Vec<u32> = s
        .iter()
        .map(|p| {
            // SAFETY: each element points to a live local.
            unsafe { **p }
        })
        .collect();
    assert_eq!(read, [1, 2]);

    // Elements with Cell fields may change through those cells while the
    // handle is read.
    let mut cells = [Cell::new(1u32), Cell::new(2), Cell::new(3)];
    // SAFETY: three initialised cells of a live local, written only through
    // their own Cell API.
    let c = unsafe { Slice::from_raw_parts(cells.as_mut_ptr(), 3) };
    for cell in &c {
        cell.set(cell.get() * 10);
    }
    let first = c.get(0).unwrap();
    for cell in c.iter().rev() {
        cell.set(cell.get() + first.get());
    }
    assert_eq!(
        c.as_slice().iter().map(Cell::get).collect::<Vec<_>>(),
        [20, 30, 40]
    );
}

#[test]
fn child_views_remain_valid_across_replacement() {
    let mut left = 1u32;
    let mut right = 2u32;
    let left = ptr::addr_of_mut!(left);
    let right = ptr::addr_of_mut!(right);
    let mut first = [left, ptr::null_mut()];
    let mut second = [right, left, ptr::null_mut()];
    let list = OptChildListCell::none();
    assert!(list.as_slice().is_empty());
    assert!(list.get(0).is_none());
    assert_eq!(size_of_val(&list), size_of::<Slice<*mut u32>>());

    let first_ptr = first.as_mut_ptr();
    let second_ptr = second.as_mut_ptr();
    let publish = |replacement| {
        let (address, count) = if replacement {
            (second_ptr, 3)
        } else {
            (first_ptr, 2)
        };
        // SAFETY: both arrays and both targets remain live and unchanged
        // until the last view is dropped. Replacement only writes the handle.
        unsafe { list.set(Slice::from_raw_parts(address, count)) };
    };
    publish(false);
    let before = list.as_slice();
    let head = list.get(0).unwrap();
    let mut iter = list.iter();
    assert_eq!(iter.next_back().unwrap().ptr(), ptr::null_mut());

    publish(true);
    assert_eq!(
        list.iter().map(|item| item.ptr()).collect::<Vec<_>>(),
        [right, left, ptr::null_mut()]
    );
    assert!(list.get(3).is_none());
    assert_eq!(
        before.iter().map(|item| item.ptr()).collect::<Vec<_>>(),
        [left, ptr::null_mut()]
    );
    assert_eq!(head.ptr(), left);
    assert_eq!(iter.next().unwrap().ptr(), left);
    assert!(iter.next().is_none());
}
