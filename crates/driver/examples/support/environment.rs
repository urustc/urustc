//! Count allocations and inject failures while an environment query runs.
use std::alloc::Layout;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering::SeqCst};
use urc_driver::compat::{
    byte_string::ByteString,
    probe_allocator::{AllocationPolicy, ProbeAllocator},
};

pub(super) static ACTIVE: AtomicBool = AtomicBool::new(false);
pub(super) static FAIL: AtomicIsize = AtomicIsize::new(-1);
pub(super) static COUNT: AtomicU64 = AtomicU64::new(0);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        if ACTIVE.load(SeqCst) {
            COUNT.fetch_add(1, SeqCst);
            let n = FAIL.load(SeqCst);
            if n == 0 {
                FAIL.store(-1, SeqCst);
                return false;
            }
            if n > 0 {
                FAIL.fetch_sub(1, SeqCst);
            }
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();
pub(super) fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    let mut out = String::with_capacity(s.len() * 2);
    for &b in s {
        out.push(b"0123456789abcdef"[(b >> 4) as usize] as char);
        out.push(b"0123456789abcdef"[(b & 15) as usize] as char);
    }
    out
}
pub(super) fn string_state(s: &ByteString) {
    print!(" {} {}", hex(s.as_bytes()), s.capacity());
}
