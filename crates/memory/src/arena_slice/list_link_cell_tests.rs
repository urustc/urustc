use super::{ArenaSlice, ListLink, ListLinkCell, Slice};
use crate::zeroed::Zeroed;

fn slice_of(values: &[u64]) -> Slice<u64> {
    Slice {
        data: values.as_ptr().cast_mut(),
        size: values.len() as u32,
    }
}

#[test]
fn list_link_cell_reads_as_a_list_link_pass_miri() {
    let values = [3u64, 5, 8];
    // SAFETY: test: `values` outlives both members and is never written.
    let (cell, link) = unsafe {
        (
            ListLinkCell::new(slice_of(&values)),
            ListLink::new(slice_of(&values)),
        )
    };
    assert_eq!(cell.len(), link.len());
    assert_eq!(cell.as_ptr(), link.as_ptr());
    assert_eq!((cell.begin(), cell.end()), (link.begin(), link.end()));
    assert_eq!(cell.at(2), link.at(2));
    assert!(!cell.empty());
    assert_eq!(cell.as_slice(), link.as_slice());
    assert_eq!(cell.iter().copied().collect::<Vec<_>>(), vec![3, 5, 8]);
    assert_eq!((&cell).into_iter().count(), 3);
    assert_eq!((cell.get(1), cell.get(3)), (Some(&5), None));
    assert_eq!(
        cell.slice_ptr().cast_const(),
        std::ptr::from_ref(&cell).cast()
    );
    let empty = ListLinkCell::<u64>::ZEROED;
    assert!(empty.empty() && empty.as_ptr().is_null() && empty.as_slice().is_empty());
    assert_eq!(empty.iter().count(), 0);
    assert!(ListLinkCell::<u64>::none().get(0).is_none());
}

#[test]
fn list_link_cell_views_survive_replacement_pass_miri() {
    let first = [1u64, 2];
    let second = [7u64, 9, 11];
    let cell = ListLinkCell::none();
    // SAFETY: test: both arrays outlive the cell and are never written.
    unsafe { cell.set(slice_of(&first)) };
    let before = cell.as_slice();
    let mut walk = cell.iter();
    assert_eq!(walk.next(), Some(&1));
    let view = ArenaSlice::from_list_link_cell(&cell);
    let link = cell.view();
    // SAFETY: test: as above, both arrays outlive the cell and are never
    // written, so the first stays readable through the earlier views.
    unsafe { cell.set(slice_of(&second)) };
    assert_eq!(link.as_slice(), &[1, 2]);
    assert_eq!((link.len(), link.is_empty()), (2, false));
    assert_eq!(link.iter().copied().collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!(cell.view().as_slice(), &[7, 9, 11]);
    assert!(ListLinkCell::<u64>::none().view().is_empty());
    assert_eq!(ListLinkCell::<u64>::none().view().iter().count(), 0);
    // The views taken before the store still read the first array.
    assert_eq!(before, &[1, 2]);
    assert_eq!(walk.next(), Some(&2));
    assert_eq!(walk.next(), None);
    assert_eq!(view.as_slice(), &[1, 2]);
    // The member reads the second one.
    assert_eq!(cell.as_slice(), &[7, 9, 11]);
    assert_eq!(
        ArenaSlice::from_list_link_cell(&cell).as_slice(),
        &[7, 9, 11]
    );
    // SAFETY: test: the result is read while `second` lives.
    assert_eq!(unsafe { cell.slice() }.as_slice(), &[7, 9, 11]);
}
