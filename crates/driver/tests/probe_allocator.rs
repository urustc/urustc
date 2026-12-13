//! The probe allocator asks its policy about every request in order, returns
//! null for a refused one and reaches `System` through the trait's default
//! `realloc` and `alloc_zeroed` only via `alloc` and `dealloc`.
use std::alloc::Layout;
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
}
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static REFUSE_AT: AtomicUsize = AtomicUsize::new(usize::MAX);
static EVENTS: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];
static NEXT: AtomicUsize = AtomicUsize::new(0);

const REFUSED: usize = 1000;
const ALLOCATED: usize = 2000;
const RELEASED: usize = 3000;

fn record(event: usize) {
    let at = NEXT.fetch_add(1, SeqCst);
    if at < EVENTS.len() {
        EVENTS[at].store(event, SeqCst);
    }
}

struct Recorder;
impl AllocationPolicy for Recorder {
    fn allocate(layout: Layout) -> bool {
        if !WATCH.with(Cell::get) {
            return true;
        }
        if REQUESTS.fetch_add(1, SeqCst) == REFUSE_AT.load(SeqCst) {
            record(REFUSED + layout.size());
            return false;
        }
        true
    }
    fn allocated(layout: Layout, pointer: *mut u8) {
        if WATCH.with(Cell::get) && !pointer.is_null() {
            record(ALLOCATED + layout.size());
        }
    }
    fn deallocate(_pointer: *mut u8, layout: Layout) {
        if WATCH.with(Cell::get) {
            record(RELEASED + layout.size());
        }
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<Recorder> = ProbeAllocator::new();

#[test]
fn policy_sees_requests_refusals_and_releases_in_order() {
    REFUSE_AT.store(1, SeqCst);
    WATCH.with(|watch| watch.set(true));
    let mut grown: Vec<u8> = Vec::with_capacity(16);
    let mut refused: Vec<u64> = Vec::new();
    let failed = refused.try_reserve_exact(4).is_err();
    grown.push(7);
    grown.reserve_exact(47);
    let zeroed = vec![0u32; 2];
    let zero = zeroed.iter().all(|&value| value == 0);
    drop(zeroed);
    let kept = grown[0];
    drop(grown);
    WATCH.with(|watch| watch.set(false));
    let events: Vec<usize> = EVENTS[..NEXT.load(SeqCst)]
        .iter()
        .map(|event| event.load(SeqCst))
        .collect();
    assert!(failed && zero && kept == 7);
    assert_eq!(
        events,
        [
            ALLOCATED + 16,
            REFUSED + 32,
            ALLOCATED + 48,
            RELEASED + 16,
            ALLOCATED + 8,
            RELEASED + 8,
            RELEASED + 48,
        ]
    );
}
