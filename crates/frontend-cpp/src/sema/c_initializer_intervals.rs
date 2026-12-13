#![forbid(unsafe_code)]
//! Declarations from dev/src/sema/c_initializer_intervals.h.

pub use super::c_initializer_intervals_cpp::{WinningInitializerSpans, WinningUnionSelections};
pub use super::c_initializer_rectangles_cpp::WinningInitializerRectangles;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CArrayWrite {
    pub first: u64,
    pub limit: u64,
    pub value: u32,
    pub rank: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CUnionSelectionSpan {
    pub selection: CArrayWrite,
    pub different: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CArrayRectangle {
    pub row: u64,
    pub row_limit: u64,
    pub column: u64,
    pub column_limit: u64,
    pub value: u32,
}

// Each version indexes the latest whole-object reset along a typed
// destination path. Siblings share their ancestor's untouched intervals.
pub struct CInitializerResets {
    pub(super) nodes_: Vec<Node>,
    pub(super) edges_: Vec<u64>,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Node {
    pub(super) left: u32,
    pub(super) right: u32,
    pub(super) floor: u32,
    pub(super) min: u32,
    pub(super) max: u32,
}
