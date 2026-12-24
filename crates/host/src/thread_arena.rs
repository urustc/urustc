//! The compiler threads' allocator.
//!
//! The compiler makes tens of millions of small, short-lived allocations,
//! on one thread or a few. This allocator serves the blocks of up to
//! [`LARGEST`] bytes of those threads from one reserved region. Each
//! thread has a seat of its own: a free list for each size class of
//! [`GRAIN`] bytes, filled from a part of the region that the seat has
//! claimed. A block has no header and is never merged or split, so taking
//! or returning one is a few loads and stores. Every other request (a
//! larger or more aligned block, a thread without a seat, a failed
//! reservation) goes to the system allocator, which is always correct.
//! The region's address space is only lent: when the system allocator
//! has none left, the region's unclaimed end is given back to it.
//!
//! No lock guards a seat's lists: only the thread that holds the seat
//! reaches them. A block belongs to no seat, so a thread keeps what it
//! frees, whichever thread allocated it, and a thread that ends leaves
//! its seat, lists and all, to the next one. A block of the region freed
//! on a thread without a seat is left unused.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ffi::{c_int, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, Once, PoisonError};

unsafe extern "C" {
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: i64,
    ) -> *mut c_void;
    fn mprotect(addr: *mut c_void, len: usize, prot: c_int) -> c_int;
    fn munmap(addr: *mut c_void, len: usize) -> c_int;
    #[cfg(target_env = "gnu")]
    fn mallopt(parameter: c_int, value: c_int) -> c_int;
}

/// `RLIMIT_AS` on Linux.
const ADDRESS_SPACE: c_int = 9;

/// `PROT_NONE`, `PROT_READ | PROT_WRITE`, and `MAP_PRIVATE |
/// MAP_ANONYMOUS | MAP_NORESERVE` on Linux.
const NO_ACCESS: c_int = 0;
const READ_WRITE: c_int = 3;
const PRIVATE_UNBACKED: c_int = 0x02 | 0x20 | 0x4000;

/// The classes' step and every block's alignment.
const GRAIN: usize = 16;
/// The largest block the region serves.
const LARGEST: usize = 1024;
const CLASSES: usize = LARGEST / GRAIN + 1;
/// The most address space the region reserves, how much of it a seat
/// claims at a time, and the share of a limited address space it takes.
const RESERVED: usize = 64 << 30;
const STEP: usize = 8 << 20;
const SHARE: usize = 4;

/// `M_MMAP_THRESHOLD` and `M_ARENA_MAX` of the GNU C library.
#[cfg(target_env = "gnu")]
const MMAP_THRESHOLD: c_int = -3;
#[cfg(target_env = "gnu")]
const ARENA_MAX: c_int = -8;

/// The program's allocator.
pub struct Arena;

/// One thread's lists and its claimed part of the region. It lies at the
/// start of the first part the seat claimed.
struct Seat {
    /// Each class's first free block; a free block's first word is the
    /// next one.
    free: [*mut u8; CLASSES],
    /// The first unused address of the claimed part and that part's end.
    next: usize,
    usable: usize,
    /// The next seat without a thread, while this one has none.
    vacant: *mut Seat,
}

/// The region's start and length; zero until it is reserved.
static BASE: AtomicUsize = AtomicUsize::new(0);
static SPAN: AtomicUsize = AtomicUsize::new(0);

/// What claiming a part of the region or a seat needs: the region's first
/// unclaimed address and the first seat no thread holds.
struct Common {
    unclaimed: usize,
    vacant: *mut Seat,
}

// SAFETY: a vacant seat is reached only through this list, under its lock.
unsafe impl Send for Common {}

static COMMON: Mutex<Common> = Mutex::new(Common {
    unclaimed: 0,
    vacant: null_mut(),
});

/// No operation under the lock allocates or leaves it half done.
fn common() -> MutexGuard<'static, Common> {
    COMMON.lock().unwrap_or_else(PoisonError::into_inner)
}

thread_local! {
    /// The seat this thread holds, or null. Neither made on demand nor
    /// destroyed, so the allocator may read it at any time.
    static SEAT: Cell<*mut Seat> = const { Cell::new(null_mut()) };
}

/// Whether `block` lies in the region.
#[inline(always)]
fn in_region(block: *mut u8) -> bool {
    (block as usize).wrapping_sub(BASE.load(Ordering::Relaxed)) < SPAN.load(Ordering::Relaxed)
}

/// The class of a block of `size` bytes, at least one.
#[inline(always)]
fn class(size: usize) -> usize {
    size.div_ceil(GRAIN)
}

/// Runs `work` as a compiler thread: its small allocations come from the
/// region, which the first call reserves, until `work` returns.
pub fn on<R>(work: impl FnOnce() -> R) -> R {
    static RESERVED_ONCE: Once = Once::new();
    RESERVED_ONCE.call_once(|| {
        share_large_blocks();
        reserve();
    });
    on_worker(work)
}

/// Runs `work` as a further compiler thread if there is a region.
pub fn on_worker<R>(work: impl FnOnce() -> R) -> R {
    /// Leaves the seat, also when `work` panics.
    struct Held;
    impl Drop for Held {
        fn drop(&mut self) {
            let seat = SEAT.replace(null_mut());
            let mut common = common();
            // SAFETY: this thread held the seat until the line above, so
            // nothing else reaches it before it is in the list.
            unsafe { (*seat).vacant = common.vacant };
            common.vacant = seat;
        }
    }
    if SPAN.load(Ordering::Relaxed) == 0 || !SEAT.get().is_null() {
        return work();
    }
    let seat = take_seat();
    if seat.is_null() {
        return work();
    }
    SEAT.set(seat);
    let _held = Held;
    work()
}

/// Has the system allocator keep the larger blocks for all threads
/// together. By default each thread allocates in an arena of its own, and
/// what another thread returns there serves none but that one: threads that
/// take turns rewriting the function bodies would hold them several times
/// over. The compiler asks for few enough of these blocks to share a lock.
///
/// A block of a megabyte or more is a mapping of its own, which grows
/// without a copy and is gone when it is returned. The default moves that
/// limit with every such block, so the memory a compilation needs would
/// depend on the order in which its tables grew.
#[cfg(target_env = "gnu")]
fn share_large_blocks() {
    // SAFETY: `mallopt` takes any parameter and value, and locks the
    // allocator's state while it changes it.
    unsafe {
        mallopt(ARENA_MAX, 1);
        mallopt(MMAP_THRESHOLD, 1 << 20);
    }
}

#[cfg(not(target_env = "gnu"))]
fn share_large_blocks() {}

fn reserve() {
    let span = span();
    // SAFETY: an anonymous mapping without access reserves address space and
    // touches no memory of the program.
    let base = unsafe { mmap(null_mut(), span, NO_ACCESS, PRIVATE_UNBACKED, -1, 0) };
    if span != 0 && base as usize != usize::MAX && !base.is_null() {
        common().unclaimed = base as usize;
        BASE.store(base as usize, Ordering::Relaxed);
        SPAN.store(span, Ordering::Relaxed);
    }
}

/// Claims the next part of the region, of [`STEP`] bytes, and makes it
/// usable; its start, or zero once the region is spent.
fn claim(common: &mut Common) -> usize {
    let at = common.unclaimed;
    if at + STEP > BASE.load(Ordering::Relaxed) + SPAN.load(Ordering::Relaxed) {
        return 0;
    }
    // SAFETY: the part lies in the region this module reserved, and no seat
    // has claimed it.
    if unsafe { mprotect(at as *mut c_void, STEP, READ_WRITE) } != 0 {
        return 0;
    }
    common.unclaimed = at + STEP;
    at
}

/// A seat no thread holds: one an ended thread left, or a new one.
fn take_seat() -> *mut Seat {
    let mut common = common();
    let seat = common.vacant;
    if !seat.is_null() {
        // SAFETY: a seat in the list is live, and the list's lock is held.
        common.vacant = unsafe { (*seat).vacant };
        return seat;
    }
    let at = claim(&mut common);
    if at == 0 {
        return null_mut();
    }
    let seat = at as *mut Seat;
    // SAFETY: the claimed part is writable, aligned to a page, larger than a
    // seat and used by nothing else.
    unsafe {
        seat.write(Seat {
            free: [null_mut(); CLASSES],
            next: at + size_of::<Seat>().next_multiple_of(GRAIN),
            usable: at + STEP,
            vacant: null_mut(),
        });
    }
    seat
}

/// The address space to reserve: [`RESERVED`], or a share of the
/// process's limit in whole steps, the rest left to the system
/// allocator.
fn span() -> usize {
    let limit = crate::resource::read_limit(ADDRESS_SPACE).map_or(u64::MAX, |l| l.rlim_cur);
    let share = usize::try_from(limit).unwrap_or(usize::MAX) / SHARE;
    share.min(RESERVED) / STEP * STEP
}

/// Gives the region's unclaimed end back to the system, for an address
/// space too small for both; whether any was given. The region grows
/// no more.
#[cold]
#[inline(never)]
fn give_back() -> bool {
    let common = common();
    let base = BASE.load(Ordering::Relaxed);
    let unused = (base + SPAN.load(Ordering::Relaxed)).saturating_sub(common.unclaimed);
    if unused == 0 {
        return false;
    }
    // SAFETY: the unclaimed end is this module's own mapping, no block lies
    // in it, and the lock keeps every thread from claiming it.
    if unsafe { munmap(common.unclaimed as *mut c_void, unused) } != 0 {
        return false;
    }
    SPAN.store(common.unclaimed - base, Ordering::Relaxed);
    true
}

/// A block from the system allocator, asked again once the region has
/// given its unclaimed end back.
///
/// # Safety
///
/// `GlobalAlloc::alloc`'s contract for `layout`.
#[inline]
unsafe fn system(layout: Layout) -> *mut u8 {
    // SAFETY: the caller's contract.
    unsafe {
        let block = System.alloc(layout);
        if block.is_null() && give_back() {
            return System.alloc(layout);
        }
        block
    }
}

impl Seat {
    /// A block of `bytes` from a further claimed part; none once the
    /// region is spent.
    #[cold]
    #[inline(never)]
    fn extend(&mut self, bytes: usize) -> *mut u8 {
        let part = claim(&mut common());
        if part == 0 {
            return null_mut();
        }
        // The rest of the last part goes on where the new one follows it,
        // and is given up, less than a block of this size, elsewhere.
        if part != self.usable {
            self.next = part;
        }
        self.usable = part + STEP;
        let block = self.next;
        self.next += bytes;
        block as *mut u8
    }
}

// SAFETY: a block is either one of the region's, `GRAIN`-aligned, of its
// class's size (at least the layout's) and handed out once until it is
// returned, or the system allocator's; a block is returned to the
// allocator it came from, told apart by its address.
unsafe impl GlobalAlloc for Arena {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let seat = SEAT.get();
        if size <= LARGEST && layout.align() <= GRAIN && !seat.is_null() {
            // SAFETY: a seat is live for good, and this thread, which holds
            // it, is its only user; no call below reaches it again.
            let seat = unsafe { &mut *seat };
            let class = class(size);
            let first = seat.free[class];
            if !first.is_null() {
                // SAFETY: a free block's first word is the next free
                // block of its class.
                seat.free[class] = unsafe { first.cast::<*mut u8>().read() };
                return first;
            }
            let (block, end) = (seat.next, seat.next + class * GRAIN);
            if end <= seat.usable {
                seat.next = end;
                return block as *mut u8;
            }
            let block = seat.extend(class * GRAIN);
            if !block.is_null() {
                return block;
            }
        }
        // SAFETY: the caller's contract for `layout`.
        unsafe { system(layout) }
    }

    #[inline]
    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if !in_region(block) {
            // SAFETY: the system allocator made `block` for `layout`.
            return unsafe { System.dealloc(block, layout) };
        }
        let seat = SEAT.get();
        if !seat.is_null() {
            // SAFETY: this thread, which holds the seat, is its only user,
            // and the block has room for a word and is no longer in use.
            unsafe {
                let class = class(layout.size());
                block.cast::<*mut u8>().write((*seat).free[class]);
                (*seat).free[class] = block;
            }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        if size > LARGEST || layout.align() > GRAIN || SEAT.get().is_null() {
            // SAFETY: the caller's contract for `layout`.
            return unsafe {
                let block = System.alloc_zeroed(layout);
                if block.is_null() && give_back() {
                    return System.alloc_zeroed(layout);
                }
                block
            };
        }
        // SAFETY: the caller's contract; a block that was made holds
        // `size` writable bytes.
        unsafe {
            let block = self.alloc(layout);
            if !block.is_null() {
                block.write_bytes(0, size);
            }
            block
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !in_region(block) {
            // SAFETY: the system allocator made `block` for `layout`; a
            // failed call leaves it as it was.
            return unsafe {
                let moved = System.realloc(block, layout, new_size);
                if moved.is_null() && give_back() {
                    return System.realloc(block, layout, new_size);
                }
                moved
            };
        }
        let size = layout.size();
        if new_size <= LARGEST && class(new_size) == class(size) {
            return block;
        }
        // SAFETY: `new_size` is a size the caller may ask for at this
        // alignment; the new block and the old hold the copied bytes
        // and do not overlap; the old block is returned once.
        unsafe {
            let moved = self.alloc(Layout::from_size_align_unchecked(new_size, layout.align()));
            if !moved.is_null() {
                std::ptr::copy_nonoverlapping(block, moved, size.min(new_size));
                self.dealloc(block, layout);
            }
            moved
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GRAIN, LARGEST, SEAT, class, in_region, on, on_worker};
    use std::hint::black_box;

    /// The tests' allocator, as an executable installs it.
    #[global_allocator]
    static ARENA: super::Arena = super::Arena;

    #[test]
    fn classes_step_by_the_grain() {
        assert_eq!(class(1), 1);
        assert_eq!(class(GRAIN), 1);
        assert_eq!(class(GRAIN + 1), 2);
        assert_eq!(class(LARGEST), LARGEST / GRAIN);
    }

    #[test]
    #[cfg_attr(miri, ignore = "Miri does not model reserved address space")]
    fn a_thread_reuses_its_blocks_and_leaves_its_seat() {
        let reused = std::thread::spawn(|| {
            on(|| {
                // The optimizer takes two blocks for two addresses.
                let address = |block: *const u64| black_box(block as usize);
                let first = Box::new([7u64; 5]);
                let at = address(first.as_ptr());
                let inside = in_region(at as *mut u8);
                drop(first);
                let second = Box::new([9u64; 5]);
                let mut grown: Vec<u64> = Vec::new();
                for value in 0..4096 {
                    grown.push(value);
                }
                let sum: u64 = grown.iter().sum();
                let again = address(second.as_ptr()) == at;
                // A block made here and freed on another compiler thread
                // is that thread's to use again.
                let moved = Box::new([1u64; 7]);
                let place = address(moved.as_ptr());
                let elsewhere = std::thread::scope(|scope| {
                    let worker = scope.spawn(move || {
                        on_worker(|| {
                            let own = SEAT.get() as usize;
                            drop(moved);
                            let next = Box::new([2u64; 7]);
                            (own, address(next.as_ptr()) == place)
                        })
                    });
                    worker.join().unwrap()
                });
                let apart = elsewhere.0 != SEAT.get() as usize;
                (
                    inside && again && elsewhere.1 && apart,
                    sum,
                    black_box(vec![0u8; 100]).iter().all(|&b| b == 0),
                )
            })
        });
        assert_eq!(reused.join().unwrap(), (true, 4095 * 4096 / 2, true));
    }
}
