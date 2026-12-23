//! `std` in an import path means the crate while the module's globs are still unresolved. Otherwise the two globs at the
//! root would wait for each other, and `text` for both.
mod text {
    use crate::{Debug, Deref};

    pub fn show<T: Deref<Target: Debug>>(value: T) -> String {
        format!("{:?}", &*value)
    }
}

use std::fmt::*;
use std::ops::*;

// A glob may bring the same crate under the same name.
mod same {
    mod facade {
        pub use std;
    }
    use facade::*;
    use std::cmp::max;

    pub fn largest() -> i32 {
        max(3, std::cmp::min(5, 4))
    }
}

// An item or a named import with the crate's name comes before the crate.
mod shadowed {
    use std::cmp::max;

    mod std {
        pub mod cmp {
            pub fn max(a: i32, b: i32) -> i32 {
                a - b
            }
        }
    }

    pub fn difference() -> i32 {
        max(3, 5)
    }
}

fn main() {
    let sum = Add::add(1, 2);
    println!("{} {sum}", text::show(Box::new([1, 2])));
    println!("{} {}", same::largest(), shadowed::difference());
}
