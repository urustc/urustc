use urc_memory::vector;

#[test]
fn assign_retains_capacity_and_initializes_the_complete_output() {
    for capacity in 0..24 {
        for old_length in 0..=capacity {
            for count in 0..32 {
                let mut values = Vec::with_capacity(capacity);
                values.resize(old_length, 0x1234_5678_u32);
                let pointer = values.as_ptr();
                let old_capacity = values.capacity();
                vector::assign(&mut values, count, 0xfedc_ba98).unwrap();
                assert_eq!(values, vec![0xfedc_ba98; count]);
                if count <= old_capacity {
                    assert_eq!(values.capacity(), old_capacity);
                    assert_eq!(values.as_ptr(), pointer);
                } else {
                    assert_eq!(values.capacity(), count);
                }
            }
        }
    }
}

#[repr(align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Aligned([u64; 8]);

#[test]
fn assign_supports_aligned_records_and_zero_sized_elements() {
    let mut records = Vec::with_capacity(12);
    records.resize(3, Aligned([0; 8]));
    for count in [0, 5, 2, 12, 13, 1, 0] {
        vector::assign(&mut records, count, Aligned([u64::MAX; 8])).unwrap();
        assert_eq!(records, vec![Aligned([u64::MAX; 8]); count]);
    }
    let mut empty_records = Vec::<()>::new();
    for count in [0, 1, 32, 3, 128, 0] {
        vector::assign(&mut empty_records, count, ()).unwrap();
        assert_eq!(empty_records.len(), count);
    }
}

#[test]
fn push_preserves_growth_and_drops_each_moved_owner_once() {
    use std::cell::RefCell;
    use std::rc::Rc;
    struct Item(usize, Rc<RefCell<Vec<usize>>>);
    impl Drop for Item {
        fn drop(&mut self) {
            self.1.borrow_mut().push(self.0);
        }
    }
    let dropped = Rc::new(RefCell::new(Vec::new()));
    let mut values = Vec::new();
    for id in 0..100 {
        let old_capacity = values.capacity();
        let old_length = values.len();
        let old_pointer = values.as_ptr();
        vector::push(&mut values, Item(id, dropped.clone())).unwrap();
        assert_eq!(values.len(), id + 1);
        assert_eq!(values[id].0, id);
        assert!(dropped.borrow().is_empty());
        if old_length < old_capacity {
            assert_eq!(values.as_ptr(), old_pointer);
            assert_eq!(values.capacity(), old_capacity);
        } else {
            let first = 64 / size_of::<Item>();
            assert_eq!(values.capacity(), (2 * old_capacity).max(first));
        }
    }
    drop(values);
    assert_eq!(*dropped.borrow(), (0..100).collect::<Vec<_>>());
    let mut zero_sized = Vec::new();
    for count in 1..100 {
        vector::push(&mut zero_sized, ()).unwrap();
        assert_eq!(zero_sized.len(), count);
    }
}

#[test]
fn scratch_exchange_transfers_allocations_without_dropping_elements() {
    use std::cell::Cell;
    use std::rc::Rc;
    struct Item(Rc<Cell<usize>>);
    impl Drop for Item {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let drops = Rc::new(Cell::new(0));
    let mut left = Vec::with_capacity(12);
    left.extend((0..5).map(|_| Item(drops.clone())));
    let mut right = Vec::with_capacity(9);
    right.extend((0..3).map(|_| Item(drops.clone())));
    let original = [
        (left.as_ptr(), left.len(), left.capacity()),
        (right.as_ptr(), right.len(), right.capacity()),
    ];
    vector::swap(&mut left, &mut right);
    assert_eq!((left.as_ptr(), left.len(), left.capacity()), original[1]);
    assert_eq!((right.as_ptr(), right.len(), right.capacity()), original[0]);
    assert_eq!(drops.get(), 0);
    let mut empty = Vec::new();
    vector::swap(&mut left, &mut empty);
    assert!(left.is_empty());
    assert_eq!((empty.as_ptr(), empty.len(), empty.capacity()), original[1]);
    assert_eq!(drops.get(), 0);
    drop((left, right, empty));
    assert_eq!(drops.get(), 8);
}

#[test]
fn scratch_exchange_preserves_zero_sized_lengths_and_empty_owners() {
    let mut left = vec![(); 9];
    let mut right = vec![(); 2];
    vector::swap(&mut left, &mut right);
    assert_eq!((left.len(), right.len()), (2, 9));
    let mut empty = Vec::new();
    vector::swap(&mut left, &mut empty);
    assert_eq!((left.len(), empty.len()), (0, 2));
    let mut other = Vec::<()>::new();
    vector::swap(&mut left, &mut other);
    assert!(left.is_empty() && other.is_empty());
}
