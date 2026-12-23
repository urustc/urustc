//! A library whose `#[global_allocator]` serves every program that uses it.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static CALLS: Cell<[(usize, usize); 4]> = const { Cell::new([(0, 0); 4]) };
    static OPEN: Cell<bool> = const { Cell::new(false) };
}

struct Counted;

fn count(entry: usize, bytes: usize) {
    if OPEN.get() {
        let mut calls = CALLS.get();
        calls[entry].0 += 1;
        calls[entry].1 += bytes;
        CALLS.set(calls);
    }
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(0, layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        count(1, layout.size());
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(2, layout.size() + layout.align());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(3, size - layout.size());
        unsafe { System.realloc(pointer, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

/// The calls that `work` makes and their bytes: `alloc`, `dealloc`,
/// `alloc_zeroed` and `realloc`.
pub fn calls<R>(work: impl FnOnce() -> R) -> ([(usize, usize); 4], R) {
    CALLS.set([(0, 0); 4]);
    OPEN.set(true);
    let result = work();
    OPEN.set(false);
    (CALLS.get(), result)
}
