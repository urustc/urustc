use super::{ExtTag, MonotonicArenaStorage};

#[repr(C)]
struct Head {
    tag: ExtTag<Head, [u64; 3], 1>,
    value: u32,
}

#[test]
fn graph_of_rederives_whole_record_provenance() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let early = arena
        .alloc_extended(
            || Head {
                tag: ExtTag::new_base(0),
                value: 3,
            },
            |h| &h.tag,
            [5u64, 6, 7],
        )
        .unwrap();
    // Fill past the first slab so `early` lies in an older slab.
    for _ in 0..4096 {
        arena.alloc_node(0u64).unwrap();
    }
    let plain: &Head = early.as_ref();
    let extra: &[u64; 3] = arena.graph_of(plain).extended_extra(|h| &h.tag).unwrap();
    assert_eq!(*extra, [5, 6, 7]);
    assert_eq!(arena.graph_of(plain).value, 3);
}

#[test]
#[should_panic(expected = "reference does not lie in this monotonic arena")]
fn graph_of_rejects_reference_outside_arena() {
    static OUTSIDE: u64 = 9;
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    arena.alloc_node(1u64).unwrap();
    let _ = arena.graph_of(&OUTSIDE);
}
