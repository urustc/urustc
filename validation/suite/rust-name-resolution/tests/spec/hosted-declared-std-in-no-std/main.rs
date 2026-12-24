#![no_std]

// A `no_std` crate finds `core` by itself. A root's `extern crate` is what
// adds `std` and `alloc` to the names every module sees.
extern crate alloc;
extern crate std;

mod counts {
    use alloc::vec::Vec;
    use std::collections::BTreeMap;

    pub fn of(words: &[&'static str]) -> Vec<(&'static str, usize)> {
        let mut counts = BTreeMap::new();
        for word in words {
            *counts.entry(*word).or_insert(0) += 1;
        }
        counts.into_iter().collect()
    }
}

mod own {
    // A module's own `std` comes before the crate's.
    pub mod std {
        pub fn name() -> &'static str {
            "own"
        }
    }

    pub fn name() -> &'static str {
        std::name()
    }
}

fn main() {
    let width = core::mem::size_of::<u32>();
    std::println!("{:?} {} {}", counts::of(&["b", "a", "b"]), own::name(), width);
}
