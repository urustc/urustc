//! The safe SmallList interface holds the same contents, grows at the same
//! points and makes the same allocator requests as the raw demands it stands
//! beside, and a refused request leaves the list as the C++ leaves it.
use std::alloc::Layout;
use std::cell::Cell;
use std::mem::MaybeUninit;
use urc_memory::owned::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_memory::scratch_list_h::SmallList;
use urc_memory::{BadAlloc, CppDefault};

const ALLOCATED: usize = 1 << 40;
const RELEASED: usize = 2 << 40;

// Per-thread, so tests running beside this one do not disturb the record.
thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static REFUSE: Cell<bool> = const { Cell::new(false) };
    static EVENTS: Cell<[usize; 64]> = const { Cell::new([0; 64]) };
    static NEXT: Cell<usize> = const { Cell::new(0) };
}

fn record(event: usize) {
    let at = NEXT.with(Cell::get);
    NEXT.with(|next| next.set(at + 1));
    EVENTS.with(|events| {
        let mut all = events.get();
        if at < all.len() {
            all[at] = event;
        }
        events.set(all);
    });
}

struct Recorder;
impl AllocationPolicy for Recorder {
    fn allocate(_layout: Layout) -> bool {
        !REFUSE.with(Cell::get)
    }
    fn allocated(layout: Layout, pointer: *mut u8) {
        if WATCH.with(Cell::get) && !pointer.is_null() {
            record(ALLOCATED + layout.size() * 32 + layout.align());
        }
    }
    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if WATCH.with(Cell::get) {
            record(RELEASED + layout.size() * 32 + layout.align());
        }
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

// The allocator events of one closure, in order.
fn events_of(run: impl FnOnce()) -> Vec<usize> {
    NEXT.with(|next| next.set(0));
    WATCH.with(|watch| watch.set(true));
    run();
    WATCH.with(|watch| watch.set(false));
    let count = NEXT.with(Cell::get);
    let all = EVENTS.with(Cell::get);
    assert!(count <= all.len(), "more events than the record holds");
    all[..count].to_vec()
}

fn refusing<R>(run: impl FnOnce() -> R) -> R {
    REFUSE.with(|refuse| refuse.set(true));
    let result = run();
    REFUSE.with(|refuse| refuse.set(false));
    result
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    kind: u8,
    // Three bytes of padding follow kind.
    target: u32,
    weight: u64,
}
impl CppDefault for Step {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}
// The widest alignment a list admits.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wide(u64);
impl CppDefault for Wide {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

fn step(i: u32) -> Step {
    Step {
        kind: (i % 7) as u8,
        target: i,
        weight: u64::from(i) * 0x1_0000_0001,
    }
}

#[test]
fn contents_survive_growth_from_inline_to_heap() {
    let mut list = SmallList::<Step, 4>::new();
    assert!(list.is_empty());
    assert_eq!(list.len(), 0);
    assert!(list.as_slice().is_empty());
    assert_eq!(list.get(0), None);
    assert_eq!(list.first(), None);
    for i in 0..100 {
        list.push(step(i)).unwrap();
        assert_eq!(list.len(), i as usize + 1);
        assert_eq!(list.last(), Some(&step(i)));
    }
    assert!(!list.is_empty());
    for (i, value) in list.iter().enumerate() {
        assert_eq!(*value, step(i as u32));
    }
    assert_eq!(list.as_slice().len(), 100);
    assert_eq!(list[37], step(37));
    assert_eq!(list.get(99), Some(&step(99)));
    assert_eq!(list.get(100), None);
    assert!(list.contains(&step(5)));
    let mut seen = 0;
    for value in &list {
        assert_eq!(value.target, seen);
        seen += 1;
    }
    assert_eq!(seen, 100);
}

#[test]
fn exclusive_views_write_in_place() {
    let mut list = SmallList::<u32, 2>::new();
    for i in 0..9 {
        list.push(i).unwrap();
    }
    for value in list.as_mut_slice() {
        *value *= 2;
    }
    list[3] = 1000;
    for value in &mut list {
        *value += 1;
    }
    if let Some(last) = list.last_mut() {
        *last = 7;
    }
    assert_eq!(list.as_slice(), &[1, 3, 5, 1001, 9, 11, 13, 15, 7]);
    // An inline list, never grown.
    let mut small = SmallList::<u32, 8>::new();
    small.push(4).unwrap();
    small.push(5).unwrap();
    small.as_mut_slice().swap(0, 1);
    assert_eq!(small.as_slice(), &[5, 4]);
}

#[test]
fn pop_truncate_and_resize_follow_the_size() {
    let mut list = SmallList::<u64, 3>::new();
    assert_eq!(list.pop(), None);
    for i in 0..10 {
        list.push(i).unwrap();
    }
    assert_eq!(list.pop(), Some(9));
    assert_eq!(list.pop(), Some(8));
    assert_eq!(list.len(), 8);
    list.truncate(20);
    assert_eq!(list.len(), 8);
    list.truncate(5);
    assert_eq!(list.as_slice(), &[0, 1, 2, 3, 4]);
    // Growing fills only the new slots; shrinking keeps the prefix.
    list.try_resize(7, 77).unwrap();
    assert_eq!(list.as_slice(), &[0, 1, 2, 3, 4, 77, 77]);
    list.try_resize(2, 5).unwrap();
    assert_eq!(list.as_slice(), &[0, 1]);
    list.try_resize(40, 3).unwrap();
    assert_eq!(list.len(), 40);
    assert!(list[2..].iter().all(|&value| value == 3));
    list.truncate(0);
    assert!(list.is_empty());
    assert_eq!(list.pop(), None);
    let mut drained = Vec::new();
    list.push(1).unwrap();
    list.push(2).unwrap();
    while let Some(value) = list.pop() {
        drained.push(value);
    }
    assert_eq!(drained, [2, 1]);
}

#[test]
fn copies_are_independent_of_their_source() {
    let filled = SmallList::<u16, 4>::try_with_len(6, 9).unwrap();
    assert_eq!(filled.as_slice(), &[9; 6]);
    let empty = SmallList::<u16, 4>::try_with_len(0, 9).unwrap();
    assert!(empty.is_empty());

    let mut source = SmallList::<u16, 4>::new();
    for i in 0..3 {
        source.push(i).unwrap();
    }
    // An inline copy and, after growth, a heap copy.
    let mut inline_copy = source.try_clone().unwrap();
    for i in 3..12 {
        source.push(i).unwrap();
    }
    let heap_copy = source.try_clone().unwrap();
    inline_copy.push(50).unwrap();
    source[0] = 99;
    assert_eq!(inline_copy.as_slice(), &[0, 1, 2, 50]);
    assert_eq!(heap_copy.as_slice(), &(0..12).collect::<Vec<u16>>()[..]);

    let mut target = SmallList::<u16, 4>::try_with_len(30, 1).unwrap();
    target.try_clone_from(&inline_copy).unwrap();
    assert_eq!(target.as_slice(), &[0, 1, 2, 50]);
    target.try_assign(&[7, 8]).unwrap();
    assert_eq!(target.as_slice(), &[7, 8]);
    target.try_assign(&[]).unwrap();
    assert!(target.is_empty());
    target.try_assign(heap_copy.as_slice()).unwrap();
    assert_eq!(target.as_slice(), heap_copy.as_slice());
}

// A list is moved by value (returned, stored in a record): its inline
// elements move with it and its heap block stays where it is.
#[test]
fn a_moved_list_keeps_its_elements() {
    fn build(count: u32) -> SmallList<u32, 4> {
        let mut list = SmallList::new();
        for i in 0..count {
            list.push(i * 3).unwrap();
        }
        list
    }
    let inline = build(3);
    let heap = build(20);
    let boxed = Box::new((inline, heap));
    let (inline, mut heap) = *boxed;
    assert_eq!(inline.as_slice(), &[0, 3, 6]);
    assert_eq!(heap.len(), 20);
    heap.push(1).unwrap();
    assert_eq!(heap[19], 57);
    assert_eq!(heap[20], 1);
}

#[test]
fn a_list_without_inline_slots_grows_from_nothing() {
    let mut list = SmallList::<Wide, 0>::new();
    assert!(list.as_slice().is_empty());
    assert_eq!(list.pop(), None);
    for i in 0..5 {
        list.push(Wide(i << 40)).unwrap();
    }
    assert_eq!(list.as_slice()[4], Wide(4 << 40));
    assert_eq!(list.as_slice().as_ptr().addr() % 16, 0);
}

// Raw demands and safe methods see one list.
#[test]
fn raw_and_safe_views_agree() {
    let mut list = SmallList::<u32, 2>::new();
    for i in 0..5u32 {
        if i % 2 == 0 {
            list.push(i).unwrap();
        } else {
            // SAFETY: list is a live owner with no other access in progress,
            // and the value is an initialized u32 outside its storage.
            unsafe { SmallList::push_back(&raw mut list, &i).unwrap() };
        }
    }
    assert_eq!(list.as_slice(), &[0, 1, 2, 3, 4]);
    // SAFETY: list is a live owner with no reference to it in use; the
    // demanded slots are below its size and initialized.
    unsafe {
        let owner = &raw mut list;
        assert_eq!(SmallList::size(owner), 5);
        assert!(!SmallList::empty(owner));
        assert_eq!(*SmallList::index_const(owner, 4), 4);
        assert_eq!(*SmallList::back(owner), 4);
        *SmallList::index(owner, 1) = 10;
        SmallList::pop_back(owner);
    }
    assert_eq!(list.as_slice(), &[0, 10, 2, 3]);
    assert_eq!(list.pop(), Some(3));
    // SAFETY: as above; the fill value is an initialized u32.
    unsafe { SmallList::resize(&raw mut list, 6, &8).unwrap() };
    assert_eq!(list.as_slice(), &[0, 10, 2, 8, 8, 8]);
}

// One scripted sequence through the raw demands and through the safe
// methods: the allocator sees the same requests and releases in the same
// order, and the lists end equal.
#[test]
fn safe_methods_make_the_raw_requests() {
    // Room for every element, so the Vecs ask for nothing while watched.
    let mut raw_contents = Vec::with_capacity(512);
    let mut safe_contents = Vec::with_capacity(512);
    let raw = events_of(|| {
        let mut list = SmallList::<Step, 2>::new();
        let owner = &raw mut list;
        // SAFETY: one live owner reached through owner alone; every value
        // is an initialized Step outside the list's storage.
        unsafe {
            for i in 0..23 {
                SmallList::push_back(owner, &step(i)).unwrap();
            }
            SmallList::resize(owner, 150, &step(1)).unwrap();
            SmallList::resize(owner, 3, &step(2)).unwrap();
            let values = [step(4); 400];
            SmallList::assign(owner, values.as_ptr(), values.len()).unwrap();
            SmallList::push_back(owner, &step(9)).unwrap();
            let copy = SmallList::from_other(owner).unwrap();
            drop(copy);
            for i in 0..SmallList::size(owner) {
                raw_contents.push((*SmallList::index_const(owner, i)).target);
            }
        }
    });
    let safe = events_of(|| {
        let mut list = SmallList::<Step, 2>::new();
        for i in 0..23 {
            list.push(step(i)).unwrap();
        }
        list.try_resize(150, step(1)).unwrap();
        list.try_resize(3, step(2)).unwrap();
        list.try_assign(&[step(4); 400]).unwrap();
        list.push(step(9)).unwrap();
        let copy = list.try_clone().unwrap();
        drop(copy);
        for value in &list {
            safe_contents.push(value.target);
        }
    });
    assert_eq!(raw_contents, safe_contents);
    assert_eq!(raw_contents.len(), 401);
    assert_eq!(raw, safe);
    // Blocks of 4, 8, 16 and 32 slots, then 150, 400 and 800, and the copy's
    // 401; each is released, the first growth leaving the inline slots.
    let requests = raw.iter().filter(|&&event| event < RELEASED).count();
    assert_eq!(requests, 8);
    assert_eq!(raw.len(), 16);
    let slots = |event: usize| (event - ALLOCATED) / 32 / size_of::<Step>();
    assert_eq!(slots(raw[0]), 4);
    assert_eq!(raw[0] % 32, 16);
}

#[test]
fn a_refused_request_leaves_the_list_as_cpp_does() {
    let mut list = SmallList::<u32, 2>::new();
    list.push(1).unwrap();
    list.push(2).unwrap();
    // push: the list is unchanged.
    assert_eq!(refusing(|| list.push(3)), Err(BadAlloc));
    assert_eq!(list.as_slice(), &[1, 2]);
    // resize: reserve fails before any slot or the size is written.
    assert_eq!(refusing(|| list.try_resize(9, 0)), Err(BadAlloc));
    assert_eq!(list.as_slice(), &[1, 2]);
    assert!(
        refusing(|| list.try_clone()).is_ok(),
        "an inline copy asks for nothing"
    );
    assert!(refusing(|| SmallList::<u32, 2>::try_with_len(3, 0)).is_err());
    // assign: the size is cleared before the request.
    assert_eq!(refusing(|| list.try_assign(&[4, 5, 6])), Err(BadAlloc));
    assert!(list.is_empty());
    list.try_assign(&[4, 5, 6]).unwrap();
    assert_eq!(list.as_slice(), &[4, 5, 6]);
    let mut other = SmallList::<u32, 2>::new();
    assert_eq!(refusing(|| other.try_clone_from(&list)), Err(BadAlloc));
    assert!(other.is_empty());
    // A request no allocator could meet fails the same way.
    assert_eq!(list.try_resize(usize::MAX / 2, 0), Err(BadAlloc));
    assert_eq!(list.as_slice(), &[4, 5, 6]);
}
