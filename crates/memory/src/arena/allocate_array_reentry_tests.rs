use super::{ArenaRef, CppDefault, MonotonicArenaStorage};
use std::cell::Cell;
use std::mem::MaybeUninit;

thread_local! {
    static ARENA: Cell<Option<ArenaRef<'static>>> = const { Cell::new(None) };
    static KEPT: Cell<Option<&'static mut [u64]>> = const { Cell::new(None) };
}

struct Reentrant(u64);
impl CppDefault for Reentrant {
    fn cpp_default() -> MaybeUninit<Self> {
        if let Some(arena) = ARENA.with(Cell::get) {
            // A default constructor that allocates from the same arena
            // through another copy of the handle (finding S-A11).
            let kept = arena.alloc_slice_fill(2, 0x55u64).unwrap();
            KEPT.with(|k| k.set(Some(kept)));
        }
        MaybeUninit::new(Reentrant(9))
    }
}

#[test]
fn cpp_default_may_allocate_from_the_same_arena() {
    let raw = Box::into_raw(Box::new(MonotonicArenaStorage::new()));
    // SAFETY: `raw` is a fresh box, reached only through this borrow
    // until it is freed at the end of the test, after every use of the
    // arena (the thread-local copy is cleared first).
    let storage: &'static mut MonotonicArenaStorage = unsafe { &mut *raw };
    let arena = storage.monotonic().as_arena_ref();
    ARENA.with(|slot| slot.set(Some(arena)));
    let slots = arena.allocate_array::<Reentrant>(3).unwrap();
    let kept = KEPT.with(Cell::take).unwrap();
    ARENA.with(|slot| slot.set(None));
    kept[0] = 1;
    for slot in slots.iter_mut() {
        slot.write(Reentrant(2));
    }
    assert_eq!(kept, &[1, 0x55]);
    // SAFETY: every element was written by the loop above.
    assert!(slots.iter().all(|s| unsafe { s.assume_init_ref() }.0 == 2));
    let empty = arena.allocate_array::<Reentrant>(0).unwrap();
    assert!(empty.is_empty());
    // SAFETY: no handle, node or reference into the storage is used
    // after this point; `raw` came from `Box::into_raw` above.
    unsafe { drop(Box::from_raw(raw)) };
}
