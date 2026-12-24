// A pointer is as safe to use after a panic as what it points to: a `Queue`
// shares the `Cell` that its `Slot` points to.
use std::cell::Cell;
use std::panic::UnwindSafe;
use std::ptr::NonNull;

struct Slot {
    count: NonNull<Cell<u32>>,
}

struct Queue {
    first: NonNull<Slot>,
}

struct Names {
    first: NonNull<String>,
}

fn guarded<T: UnwindSafe>() {}

fn main() {
    guarded::<Names>();
    guarded::<Queue>();
}
