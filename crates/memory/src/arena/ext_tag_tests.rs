use super::{ExtTag, MonotonicArenaStorage};

struct V {
    small: ExtTag<V, u8, 1>,
    large: ExtTag<V, [u64; 8], 1>,
    id: u32,
}

fn plain_v(id: u32) -> V {
    V {
        small: ExtTag::new_base(0),
        large: ExtTag::new_base(0),
        id,
    }
}

#[test]
fn sealed_tag_reads_only_its_own_extra() {
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let node = arena
        .alloc_extended(|| plain_v(4), |v| &v.small, 0xABu8)
        .unwrap();
    assert_eq!(node.small.raw(), 1);
    assert_eq!(node.large.raw(), 0);
    assert_eq!(node.id, 4);
    assert_eq!(node.extended_extra(|v| &v.small).copied(), Some(0xAB));
    assert!(node.extended_extra(|v| &v.large).is_none());
    let graph = node.as_graph_ref();
    assert_eq!(graph.extended_extra(|v| &v.small).copied(), Some(0xAB));
    assert!(graph.extended_extra(|v| &v.large).is_none());
    let plain = arena.alloc_node(plain_v(5)).unwrap();
    assert!(plain.extended_extra(|v| &v.small).is_none());
}

#[test]
#[should_panic(expected = "field does not lie inside holder")]
fn sealing_a_foreign_tag_panics() {
    static PLAIN: V = V {
        small: ExtTag::new_base(0),
        large: ExtTag::new_base(0),
        id: 0,
    };
    let mut storage = MonotonicArenaStorage::new();
    let arena = storage.monotonic();
    let _ = arena.alloc_extended(|| plain_v(1), |_| &PLAIN.small, 0u8);
}

#[test]
#[should_panic(expected = "extended tag requires ArenaRef::alloc_extended")]
fn minting_the_extended_value_panics() {
    let _ = ExtTag::<V, u8, 1>::new_base(std::hint::black_box(1));
}
