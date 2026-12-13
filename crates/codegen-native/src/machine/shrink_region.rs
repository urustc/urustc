//! Translation of dev/src/machine/shrink_region.h.

#[derive(Default)]
pub struct ShrinkGraph {
    // Rust drops fields in declaration order, C++ in reverse.
    pub short_return: Vec<u8>,
    pub counts: Vec<u32>,
    pub returns: Vec<u8>,
    pub tabled: Vec<u8>,
    pub needs: Vec<u8>,
    pub succs: Vec<Vec<u32>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShrinkPlan {
    Wide,
    Narrow,
    Minimal,
}

#[derive(Default)]
pub struct ShrinkRegion {
    pub exits: Vec<u32>,
    pub copied: Vec<u8>,
    pub region: Vec<u8>,
}

pub use super::shrink_region_cpp::{exit_reaching, framed_blocks, shrink_region};
