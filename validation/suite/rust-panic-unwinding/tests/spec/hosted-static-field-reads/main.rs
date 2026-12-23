// A function that moves fields on some paths, and reads and writes the fields
// of statics in between. No scope destroys a static.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Small(u8),
    Large(u32),
}

static LIMITS: (Kind, [Kind; 2], u32) = (Kind::Small(3), [Kind::Large(40), Kind::Small(9)], 5);
static mut TAKEN: (u32, [u32; 2]) = (0, [0; 2]);

thread_local! {
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

struct Part(u32);

impl Drop for Part {
    fn drop(&mut self) {
        DROPPED.set(DROPPED.get() * 3 + self.0);
    }
}

struct Whole {
    a: Part,
    b: Part,
    c: Part,
    d: Part,
    e: Part,
    f: Part,
}

#[inline(never)]
fn take(part: Part, limit: Kind, stop: u32) {
    // SAFETY: the program has one thread.
    unsafe { TAKEN.1[(part.0 & 1) as usize] += 1 };
    if part.0 == stop {
        panic!("{limit:?}");
    }
}

fn run(whole: Whole, way: u32, stop: u32) -> Kind {
    take(Part(0), LIMITS.0, stop);
    let mut last = LIMITS.0;
    if way & 1 != 0 {
        take(whole.a, LIMITS.0, stop);
        last = LIMITS.1[0];
    }
    if way & 2 != 0 {
        take(whole.b, last, stop);
        // SAFETY: the program has one thread.
        unsafe { TAKEN.0 += 1 };
        last = LIMITS.1[1];
    }
    if way & 4 != 0 {
        take(whole.c, last, stop);
        last = LIMITS.0;
    }
    if way & 8 != 0 {
        take(whole.d, last, stop);
        last = LIMITS.1[(way & 1) as usize];
    }
    if way & 16 != 0 {
        take(whole.e, last, stop);
        last = Kind::Large(LIMITS.2);
    }
    if way & 32 != 0 {
        take(whole.f, last, stop);
        last = LIMITS.1[0];
    }
    last
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut sum = 0u64;
    for way in 0..64 {
        for stop in 0..7 {
            DROPPED.set(0);
            let whole = Whole { a: Part(1), b: Part(2), c: Part(3), d: Part(4), e: Part(5), f: Part(6) };
            let last = catch_unwind(AssertUnwindSafe(|| run(whole, way, stop)));
            if way == 45 {
                println!("{stop} {:?} {}", last.as_ref().ok(), DROPPED.get());
            }
            let last = last.map_or(1, |kind| if kind == LIMITS.0 { 2 } else { 3 });
            sum = sum.wrapping_mul(31).wrapping_add(u64::from(DROPPED.get()) * last);
        }
    }
    // SAFETY: the program has one thread.
    let (second, by_number) = unsafe { (TAKEN.0, TAKEN.1) };
    println!("{sum} {second} {by_number:?}");
}
