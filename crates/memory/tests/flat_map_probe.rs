use urc_memory::flat_map_h::{FlatMap, FlatMapHash};

#[derive(Default)]
struct Collisions;
impl FlatMapHash<u32> for Collisions {
    fn hash(&self, _: &u32) -> u64 {
        7
    }
}

#[test]
fn masked_probes_survive_collisions_growth_and_shrinking_clears() {
    let mut map = FlatMap::<u32, u64, Collisions>::new();
    assert!(map.find(&0).is_null());
    for key in 0..90 {
        map.insert(&key, &(key as u64 * 31)).unwrap();
    }
    for key in 0..90 {
        let value = map.find(&key);
        assert!(!value.is_null());
        {
            // SAFETY: find returned this map's initialized value; no growth or
            // conflicting access occurs before this immediate copied read.
            let hoisted = unsafe { *value };
            assert_eq!(hoisted, key as u64 * 31)
        };
    }
    assert!(map.find(&999).is_null());
    map.clear_expected(0).unwrap();
    assert!(map.find(&0).is_null());
    for key in [10, 20, 30] {
        map.insert(&key, &(key as u64)).unwrap();
    }
    let a = map.find(&10);
    let b = map.find(&20);
    // SAFETY: both initialized values occupy distinct live slots. These
    // pointers remain valid without growth/clear; no references are retained.
    unsafe {
        *a = 123;
        *b = 456;
        assert_eq!((*a, *b), (123, 456));
    }
}

// get and contains follow the probe find follows, through a shared borrow.
#[test]
fn shared_lookups_see_what_find_sees() {
    let mut map = FlatMap::<u32, u64, Collisions>::new();
    assert_eq!(map.get(&0), None);
    assert!(!map.contains(&0));
    for key in 0..200 {
        map.insert(&key, &(key as u64 + 1)).unwrap();
        assert_eq!(map.get(&key), Some(&(key as u64 + 1)));
    }
    let shared = &map;
    let (first, last) = (shared.get(&0), shared.get(&199));
    assert_eq!((first, last), (Some(&1), Some(&200)));
    for key in 0..200 {
        assert!(shared.contains(&key));
        assert_eq!(shared.get(&key).copied(), Some(key as u64 + 1));
    }
    assert_eq!(shared.get(&200), None);
    assert!(!shared.contains(&1000));
    if let Some(value) = map.find_mut(&7) {
        *value = 70;
    }
    assert_eq!(map.get(&7), Some(&70));
    assert_eq!(map.size(), 200);
    map.clear().unwrap();
    assert_eq!(map.get(&7), None);
    map.clear_expected(0).unwrap();
    assert!(!map.contains(&7));
}
