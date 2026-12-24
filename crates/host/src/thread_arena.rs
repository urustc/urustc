//! The compiler thread's allocator.
//!
//! The compiler runs on one thread and makes tens of millions of small,
//! short-lived allocations. This allocator serves that thread's blocks
//! of up to [`LARGEST`] bytes from one reserved region: a free list for
//! each size class of [`GRAIN`] bytes, filled from the region's unused
//! end. A block has no header and is never merged or split, so taking
//! or returning one is a few loads and stores. Every other request (a
//! larger or more aligned block, any other thread, a failed
//! reservation) goes to the system allocator, which is always correct.
//! The region's address space is only lent: when the system allocator
//! has none left, the region's unused end is given back to it.
//!
//! No lock guards the lists: [`on`] names the one thread that may reach
//! them by the extent of its stack, and each call checks that it runs
//! there. A block of the region freed on another thread is left unused.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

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
/// The most address space the region reserves, how much of it one step
/// makes usable, and the share of a limited address space it takes.
const RESERVED: usize = 64 << 30;
const STEP: usize = 8 << 20;
const SHARE: usize = 4;

/// The program's allocator.
pub struct Arena;

/// The lists and the region's unused part, which only the compiler
/// thread reads or writes.
struct State {
    /// Each class's first free block; a free block's first word is the
    /// next one.
    free: [*mut u8; CLASSES],
    /// The first unused address and the end of the usable part.
    next: usize,
    usable: usize,
}

struct Shared(UnsafeCell<State>);

// SAFETY: the state is reached only by the thread whose stack `on`
// recorded, checked by `on_thread` before every access.
unsafe impl Sync for Shared {}

static STATE: Shared = Shared(UnsafeCell::new(State {
    free: [std::ptr::null_mut(); CLASSES],
    next: 0,
    usable: 0,
}));

/// The region's start and length; zero until it is reserved.
static BASE: AtomicUsize = AtomicUsize::new(0);
static SPAN: AtomicUsize = AtomicUsize::new(0);
/// The compiler thread's stack below [`on`]'s frame: its lowest address
/// taken for it and its length; zero while no thread is named.
static STACK: AtomicUsize = AtomicUsize::new(0);
static DEPTH: AtomicUsize = AtomicUsize::new(0);

/// Whether the caller runs on the compiler thread, below [`on`]'s frame.
#[inline(always)]
fn on_thread() -> bool {
    let here = 0u8;
    let at = &raw const here as usize;
    at.wrapping_sub(STACK.load(Ordering::Relaxed)) < DEPTH.load(Ordering::Relaxed)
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

/// Whether a thread is named: one at a time.
static NAMED: AtomicBool = AtomicBool::new(false);

/// Runs `work` as the compiler thread, whose stack has `stack` bytes:
/// its small allocations come from the region until `work` returns.
/// While another thread is named, `work` just runs.
pub fn on<R>(stack: usize, work: impl FnOnce() -> R) -> R {
    if NAMED.swap(true, Ordering::Acquire) {
        return work();
    }
    let top = 0u8;
    let top = &raw const top as usize;
    if SPAN.load(Ordering::Relaxed) == 0 {
        let span = span();
        // SAFETY: an anonymous mapping without access reserves address
        // space and touches no memory of the program.
        let base = unsafe {
            mmap(
                std::ptr::null_mut(),
                span,
                NO_ACCESS,
                PRIVATE_UNBACKED,
                -1,
                0,
            )
        };
        if span != 0 && base as usize != usize::MAX && !base.is_null() {
            // SAFETY: this thread holds the name and has not yet stated
            // its stack, so nothing else reaches the state.
            let state = unsafe { &mut *STATE.0.get() };
            (state.next, state.usable) = (base as usize, base as usize);
            BASE.store(base as usize, Ordering::Relaxed);
            SPAN.store(span, Ordering::Relaxed);
        }
    }
    if SPAN.load(Ordering::Relaxed) != 0 {
        // The frames `work` runs in lie below this one; a megabyte of
        // the stack stays unclaimed above its end.
        let depth = stack.saturating_sub(1 << 20).min(top);
        STACK.store(top - depth, Ordering::Relaxed);
        DEPTH.store(depth, Ordering::Relaxed);
    }
    let done = work();
    DEPTH.store(0, Ordering::Relaxed);
    NAMED.store(false, Ordering::Release);
    done
}

/// The address space to reserve: [`RESERVED`], or a share of the
/// process's limit in whole steps, the rest left to the system
/// allocator.
fn span() -> usize {
    let limit = crate::resource::read_limit(ADDRESS_SPACE).map_or(u64::MAX, |l| l.rlim_cur);
    let share = usize::try_from(limit).unwrap_or(usize::MAX) / SHARE;
    share.min(RESERVED) / STEP * STEP
}

/// Gives the region's unused end back to the system, for an address
/// space too small for both; whether any was given. The region grows
/// no more.
#[cold]
#[inline(never)]
fn give_back() -> bool {
    if !on_thread() {
        return false;
    }
    // SAFETY: the compiler thread is the state's only user.
    let state = unsafe { &mut *STATE.0.get() };
    let base = BASE.load(Ordering::Relaxed);
    let unused = (base + SPAN.load(Ordering::Relaxed)).saturating_sub(state.usable);
    if unused == 0 {
        return false;
    }
    // SAFETY: the unused end is this module's own mapping, and no
    // block lies in it.
    if unsafe { munmap(state.usable as *mut c_void, unused) } != 0 {
        return false;
    }
    SPAN.store(state.usable - base, Ordering::Relaxed);
    true
}

/// A block from the system allocator, asked again once the region has
/// given its unused end back.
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

impl State {
    /// A block of `bytes` from the region's unused end, made usable a
    /// step at a time; none once the region is spent.
    #[cold]
    #[inline(never)]
    fn extend(&mut self, bytes: usize) -> *mut u8 {
        let end = BASE.load(Ordering::Relaxed) + SPAN.load(Ordering::Relaxed);
        if self.usable + STEP > end {
            return std::ptr::null_mut();
        }
        // SAFETY: the step lies in the region this module reserved and
        // nothing else maps.
        if unsafe { mprotect(self.usable as *mut c_void, STEP, READ_WRITE) } != 0 {
            return std::ptr::null_mut();
        }
        self.usable += STEP;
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
        if size <= LARGEST && layout.align() <= GRAIN && on_thread() {
            // SAFETY: the compiler thread is the state's only user.
            let state = unsafe { &mut *STATE.0.get() };
            let class = class(size);
            let first = state.free[class];
            if !first.is_null() {
                // SAFETY: a free block's first word is the next free
                // block of its class.
                state.free[class] = unsafe { first.cast::<*mut u8>().read() };
                return first;
            }
            let (block, end) = (state.next, state.next + class * GRAIN);
            if end <= state.usable {
                state.next = end;
                return block as *mut u8;
            }
            let block = state.extend(class * GRAIN);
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
        if on_thread() {
            // SAFETY: the compiler thread is the state's only user, and
            // the block has room for a word and is no longer in use.
            unsafe {
                let state = &mut *STATE.0.get();
                let class = class(layout.size());
                block.cast::<*mut u8>().write(state.free[class]);
                state.free[class] = block;
            }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        if size > LARGEST || layout.align() > GRAIN || !on_thread() {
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
    use super::{GRAIN, LARGEST, class, in_region, on};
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
    fn the_named_thread_reuses_its_blocks() {
        let thread = std::thread::Builder::new().stack_size(8 << 20);
        let reused = thread.spawn(|| {
            on(8 << 20, || {
                // The optimizer takes two blocks for two addresses.
                let address = |block: &[u64; 5]| black_box(&raw const *block as usize);
                let first = Box::new([7u64; 5]);
                let at = address(&first);
                let inside = in_region(at as *mut u8);
                drop(first);
                let second = Box::new([9u64; 5]);
                let mut grown: Vec<u64> = Vec::new();
                for value in 0..4096 {
                    grown.push(value);
                }
                let sum: u64 = grown.iter().sum();
                let again = address(&second) == at;
                (
                    inside && again,
                    sum,
                    black_box(vec![0u8; 100]).iter().all(|&b| b == 0),
                )
            })
        });
        assert_eq!(
            reused.unwrap().join().unwrap(),
            (true, 4095 * 4096 / 2, true)
        );
    }
}
