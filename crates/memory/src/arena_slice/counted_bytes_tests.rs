use super::*;
use crate::arena_h::MonotonicArenaStorage;
use crate::node::DraftVal;

#[repr(C)]
struct Holder {
    value: CountedByteLink<u8, bool>,
}
impl Zeroed for Holder {
    const ZEROED: Self = Self {
        value: CountedByteLink::null(),
    };
}

#[test]
fn counted_bytes_survive_the_input_and_further_allocations() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    for (count, width) in [(0u32, 1u8), (3, 1), (3, 2), (3, 4)] {
        let len = count as usize * width as usize;
        let record = arena
            .copy_counted_bytes(&vec![17; len], || CountedByteHeader {
                count,
                width,
                aux_a: 5u8,
                aux_b: true,
            })
            .unwrap();
        arena.copy_bytes_slice(b"later").unwrap();
        let mut link = DraftVal::new(CountedByteLink::null());
        link.set_counted_bytes(|field| field, Some(record));
        let (h, bytes) = link.get().unwrap();
        assert_eq!(
            (h.count, h.width, h.aux_a, h.aux_b),
            (count, width, 5, true)
        );
        assert_eq!(bytes, vec![17; len]);
    }
}

#[test]
#[should_panic(expected = "encoded string byte count mismatch")]
fn counted_bytes_reject_an_inconsistent_header() {
    let mut storage = MonotonicArenaStorage::new();
    let _ = storage
        .monotonic()
        .copy_counted_bytes(b"x", || CountedByteHeader {
            count: 1,
            width: 2,
            aux_a: 0u8,
            aux_b: false,
        });
}

#[test]
fn counted_bytes_link_with_their_tail_pass_miri() {
    let mut storage = MonotonicArenaStorage::new();
    let bytes = storage
        .monotonic()
        .copy_counted_bytes(b"abcdef", || CountedByteHeader {
            count: 3,
            aux_a: 7,
            width: 2,
            aux_b: true,
        })
        .unwrap();
    let copy = bytes;
    assert_eq!(copy.as_ptr(), bytes.as_ptr());
    let mut draft = DraftVal::<Holder>::zeroed();
    assert!(draft.as_ref().value.get().is_none());
    draft.set_counted_bytes(|h| &h.value, Some(bytes));
    let (header, tail) = draft.as_ref().value.get().unwrap();
    assert_eq!(
        (header.count, header.aux_a, header.width, header.aux_b),
        (3, 7, 2, true)
    );
    assert_eq!(tail, b"abcdef");
    draft.set_counted_bytes(|h| &h.value, None);
    assert!(draft.as_ref().value.get().is_none());
}
