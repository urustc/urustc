//! Translation of dev/src/opt/loops.h.
use super::lowir_instruction_h::{BlockId, Value, kNoId};
use crate::compat::indexed::OwnedLoopIntervals;

// Natural loops: back edges into a dominating header, reverse latch search,
// nesting by containment. Handler loops and excess memberships are omitted.
#[repr(C)]
pub struct Loop {
    pub header: BlockId,
    // Use Rust field destruction to release scratch in the original order.
    pub latches: Vec<BlockId>,
    pub blocks: Vec<BlockId>, // header first
    pub preheader: BlockId,
    pub parent: u32,
}

#[derive(Default)]
pub struct LoopForest {
    // Use Rust field destruction to release scratch in the original order
    // (OwnedLoopIntervals drops leave, enter, dropped, innermost).
    pub mark: Vec<u32>,
    pub partial: bool,
    pub innermost: OwnedLoopIntervals,
    pub loops: Vec<Loop>,
    pub epoch: u32,
}

// An address root and a constant byte offset through index/addr/pointer copies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Located {
    pub root: Value,
    pub offset: i64,
    pub known: bool,
}

// find_loops, in_loop and locate are declared here in C++; their bodies belong
// to the separate loops_cpp module. Rust has no non-FFI forward declarations.

// The source's default member initializers for this independent address fact.
#[derive(Clone, Copy)]
pub struct Strided {
    pub base: Value,
    pub offset: i64,
    pub stride: u64,
}
impl Default for Strided {
    fn default() -> Self {
        Self {
            base: Value::none(),
            offset: 0,
            stride: 0,
        }
    }
}
// Additional free declarations retain their separate loops_cpp definitions:
// rare_float_path, make_loop_preheader, make_loop_latch, separate_nested_loop,
// claim_loop, loop_claimed,
// locate_steps, address_object, index_upper_bound,
// strided_address, strided_apart, same_place, read_before_loop, table_entry,
// read_in_preheader, fold_header_phis, counted_trips.
// The separate loop_unrolling_cpp owns the loop-copy helpers, including
// from_induction, indexes_local_array, has_contiguous_float_work,
// loop_uses_vectors, indirect_word_reduction, straighten_single_pass_loop,
// unrolled_size and clone_counted_loop.

// A second signed 32-bit bound of a counted loop.
#[derive(Clone, Copy)]
pub struct CountedUnrollGuard {
    pub block: BlockId,
    pub exit: BlockId,
    pub start: Value,
    pub bound: Value,
}

impl Default for CountedUnrollGuard {
    fn default() -> Self {
        Self {
            block: kNoId,
            exit: kNoId,
            start: Value::none(),
            bound: Value::none(),
        }
    }
}
