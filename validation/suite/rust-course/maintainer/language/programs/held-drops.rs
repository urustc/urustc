//# bin main -Cpanic=unwind
// Values that pass through registers are destroyed once on every path
// (`src/lower/held.rs`).
use std::cell::Cell;
use std::hint::black_box;
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Loud<'a>(&'a Cell<u32>, u8);

impl Drop for Loud<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() * 10 + u32::from(self.1));
    }
}

#[inline(never)]
fn loud(c: &Cell<u32>, n: u8) -> Loud<'_> {
    Loud(c, n)
}

#[inline(never)]
fn fail(on: bool) -> u8 {
    if on {
        std::panic::resume_unwind(Box::new(1));
    }
    4
}

#[inline(never)]
fn eat(_: Loud<'_>, n: u8) -> u8 {
    n
}

/// Each `Loud` is destroyed once, also when the next argument panics.
#[inline(never)]
fn guarded(c: &Cell<u32>, on: bool) -> u8 {
    let a = loud(c, 1);
    let b = a;
    let _kept = loud(c, 2);
    eat(b, fail(false)) + eat(loud(c, 3), fail(on))
}

fn main() {
    for on in [false, true] {
        let c = Cell::new(0);
        let r = catch_unwind(AssertUnwindSafe(|| guarded(&c, black_box(on)))).ok();
        println!("{r:?} {}", c.get());
    }
}
//# output
Some(8) 132
None 132
