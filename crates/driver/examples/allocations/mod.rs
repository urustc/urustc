//! Allocation counts and failure injection for the token and literal probes.
use std::alloc::Layout;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering::SeqCst};
use urc_driver::compat::probe_allocator::AllocationPolicy;
pub(super) static ACTIVE: AtomicBool = AtomicBool::new(false);
pub(super) static FAIL: AtomicIsize = AtomicIsize::new(-1);
pub(super) static COUNT: AtomicU64 = AtomicU64::new(0);
pub(super) static SIZES: [AtomicU64; 4096] = [const { AtomicU64::new(0) }; 4096];
pub(super) struct ProbePolicy<const TRACK_RELEASES: bool>;
impl<const TRACK_RELEASES: bool> AllocationPolicy for ProbePolicy<TRACK_RELEASES> {
    fn allocate(layout: Layout) -> bool {
        if ACTIVE.load(SeqCst) {
            let i = COUNT.fetch_add(1, SeqCst) as usize;
            SIZES[i].store(layout.size() as u64, SeqCst);
            let fail = FAIL.load(SeqCst);
            if fail == 0 {
                FAIL.store(-1, SeqCst);
                return false;
            }
            if fail > 0 {
                FAIL.fetch_sub(1, SeqCst);
            }
        }
        true
    }
    fn deallocate(_p: *mut u8, layout: Layout) {
        if TRACK_RELEASES && ACTIVE.load(SeqCst) {
            let i = COUNT.fetch_add(1, SeqCst) as usize;
            SIZES[i].store((1u64 << 63) | layout.size() as u64, SeqCst);
        }
    }
}
