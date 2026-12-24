// A `static mut` is reached through a raw pointer, so the borrow checker keeps
// no loan of it. The program itself must see to it that nothing overlaps in
// time; what it reads and writes through two references is one object.
#![allow(static_mut_refs)]

struct Counters {
    hits: u32,
    misses: u32,
    last: [u8; 4],
}

static mut COUNTERS: Counters = Counters {
    hits: 1,
    misses: 2,
    last: [0; 4],
};

/// Both references are made before either is used.
unsafe fn two_references() -> u32 {
    unsafe {
        let first = &mut COUNTERS;
        let second = &mut COUNTERS;
        second.hits += 10;
        first.hits += 100;
        COUNTERS.hits
    }
}

/// The static is assigned by its name while a reference to it is in use.
unsafe fn store_beside_a_reference() -> (u32, u32) {
    unsafe {
        let counters = &mut COUNTERS;
        COUNTERS.misses = 5;
        counters.hits = 7;
        (COUNTERS.hits, counters.misses)
    }
}

/// Each round takes another reference, and the first one outlives them all.
unsafe fn in_a_loop() -> [u8; 4] {
    unsafe {
        let whole = &mut COUNTERS.last;
        for at in 0..4 {
            let place = &mut COUNTERS.last[at];
            *place = at as u8 + 1;
        }
        whole[0] = 9;
        COUNTERS.last
    }
}

fn main() {
    unsafe {
        println!("{}", two_references());
        println!("{:?}", store_beside_a_reference());
        println!("{:?}", in_a_loop());
    }
}
