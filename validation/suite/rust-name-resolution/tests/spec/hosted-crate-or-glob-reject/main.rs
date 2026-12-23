//! The glob brings a module `std`, which does not shadow the crate `std`: the second import could mean either.
mod facade {
    pub mod std {
        pub struct Marker;
    }
}

use facade::*;
use std::fmt::Debug;

fn main() {
    let _: &dyn Debug = &1;
}
