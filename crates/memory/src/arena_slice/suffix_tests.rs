use super::Slice;

#[test]
fn suffix_keeps_the_bounded_allocation_and_end_identity() {
    let values = [4, 7, 9];
    let source = Slice {
        data: values.as_ptr().cast_mut(),
        size: values.len() as u32,
    };
    let middle = source.suffix(1).unwrap();
    assert_eq!(middle.as_ptr(), values.as_ptr().wrapping_add(1).cast_mut());
    assert_eq!(middle.as_slice(), &[7, 9]);
    let end = source.suffix(3).unwrap();
    assert_eq!(end.as_ptr(), source.end());
    assert!(end.as_slice().is_empty());
    assert!(source.suffix(4).is_none());
    assert!(Slice::<u8>::none().suffix(0).unwrap().as_ptr().is_null());
}
