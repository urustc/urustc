//! Translation of dev/src/native/select/loop_split.h.
use super::selector_facts_h::SplitMove;
use super::selector_state_h::AllocationRange;

// SelectorState is forward-declared in C++. reset, candidates, plan and
// plan_homes retain their definitions in loop_split_cpp (still pending).
// plan takes a nullable conflicts vector; plan_homes defaults bound to u64::MAX.
// Rust has no non-FFI method forward declarations; no stubs stand in for them.
#[repr(C)]
#[derive(Default)]
pub struct LoopSplitter {
    pub cost: u64,
    // Natural loops in CSR order (header first), then block execution weights.
    pub loop_first: Vec<u32>,
    pub loop_blocks: Vec<u32>,
    pub weights: Vec<u64>,
    // plan's result, retained across inline inside queries.
    pub ranges: Vec<AllocationRange>,
    pub blocks: Vec<u32>,
    pub moves: Vec<SplitMove>,
    pub homed: Vec<u32>,
    pub(super) order_: Vec<u32>,
    pub(super) range_at_: Vec<u32>,
    pub(super) used_at_: Vec<u32>,
    pub(super) inside_at_: Vec<u32>,
    pub(super) reload_at_: Vec<u32>,
    pub(super) loop_at_: Vec<u32>,
    pub(super) chosen_: Vec<u32>,
    pub(super) split_at_: Vec<u32>,
    pub(super) exc_succ_first_: Vec<u32>,
    pub(super) exc_succs_: Vec<u32>,
    pub(super) epoch_: u32,
    pub(super) split_epoch_: u32,
}
impl LoopSplitter {
    pub fn inside(&self, b: u32) -> bool {
        self.inside_at_[b as usize] == self.epoch_
    }
}
impl Drop for LoopSplitter {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.exc_succs_));
        drop(std::mem::take(&mut self.exc_succ_first_));
        drop(std::mem::take(&mut self.split_at_));
        drop(std::mem::take(&mut self.chosen_));
        drop(std::mem::take(&mut self.loop_at_));
        drop(std::mem::take(&mut self.reload_at_));
        drop(std::mem::take(&mut self.inside_at_));
        drop(std::mem::take(&mut self.used_at_));
        drop(std::mem::take(&mut self.range_at_));
        drop(std::mem::take(&mut self.order_));
        drop(std::mem::take(&mut self.homed));
        drop(std::mem::take(&mut self.moves));
        drop(std::mem::take(&mut self.blocks));
        drop(std::mem::take(&mut self.ranges));
        drop(std::mem::take(&mut self.weights));
        drop(std::mem::take(&mut self.loop_blocks));
        drop(std::mem::take(&mut self.loop_first));
    }
}
