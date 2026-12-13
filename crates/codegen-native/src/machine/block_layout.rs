//! Translation of dev/src/machine/block_layout.h.

use crate::compat::{BadAlloc, vector};

pub use super::machine_block_layout_cpp::{find_placement_loops, placement_frequencies};

pub const kNoBlock: u32 = 0xffff_ffff;

#[derive(Default)]
pub struct PlacementGraph {
    // Rust drops fields in declaration order, the reverse of C++.
    pub succs: Vec<u32>,
    pub succ_first: Vec<u32>,
}

impl PlacementGraph {
    pub fn size(&self) -> u32 {
        if self.succ_first.is_empty() {
            0
        } else {
            (self.succ_first.len() - 1) as u32
        }
    }
}

#[derive(Default)]
pub struct PlacementLoops {
    pub members: Vec<u32>,
    pub first: Vec<u32>,
    pub parent: Vec<u32>,
    pub header: Vec<u32>,
    pub innermost: Vec<u32>,
    pub post: Vec<u32>,
    pub back: Vec<u8>,
}

impl PlacementLoops {
    pub fn contains(&self, r#loop: u32, block: u32) -> bool {
        let mut l = self.innermost[block as usize];
        while l != kNoBlock {
            if l == r#loop {
                return true;
            }
            l = self.parent[l as usize];
        }
        false
    }

    pub fn is_header(&self, block: u32) -> bool {
        self.innermost[block as usize] != kNoBlock
            && self.header[self.innermost[block as usize] as usize] == block
    }

    pub fn count(&self) -> u32 {
        self.header.len() as u32
    }
}

pub const kMaxRotatedRun: u32 = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub(super) weight: u64,
    pub(super) from: u32,
    pub(super) to: u32,
    pub(super) level: u32,
}

pub struct LoopChains<'a> {
    pub(super) link_cost_: Vec<u64>,
    pub(super) sides_: Vec<u32>,
    pub(super) heads_: Vec<u32>,
    pub(super) run_: Vec<u32>,
    pub(super) entering_: Vec<u32>,
    pub(super) side_head_: Vec<u32>,
    pub(super) run_head_: Vec<u32>,
    pub(super) tail_: Vec<u32>,
    pub(super) head_: Vec<u32>,
    pub(super) prev_: Vec<u32>,
    pub(super) next_: Vec<u32>,
    pub(super) weight_: Vec<u64>,
    pub(super) level_first_: Vec<u32>,
    pub(super) edges_: Vec<Edge>,
    pub(super) loops_: &'a PlacementLoops,
    pub(super) graph_: &'a PlacementGraph,
}

impl<'a> LoopChains<'a> {
    pub fn new(graph: &'a PlacementGraph, loops: &'a PlacementLoops) -> Self {
        Self {
            graph_: graph,
            loops_: loops,
            edges_: Vec::new(),
            level_first_: Vec::new(),
            weight_: Vec::new(),
            next_: Vec::new(),
            prev_: Vec::new(),
            head_: Vec::new(),
            tail_: Vec::new(),
            run_head_: Vec::new(),
            side_head_: Vec::new(),
            entering_: Vec::new(),
            run_: Vec::new(),
            heads_: Vec::new(),
            sides_: Vec::new(),
            link_cost_: Vec::new(),
        }
    }

    pub fn order(
        &mut self,
        slot_weight: &[u64],
        mut cost: impl FnMut(u32, u32) -> Result<u64, BadAlloc>,
        order: &mut Vec<u32>,
    ) -> Result<(), BadAlloc> {
        self.prepare(slot_weight)?;
        for l in (0..self.loops_.count()).rev() {
            self.join(l)?;
            if self.run_head_[l as usize] != kNoBlock {
                self.rotate(l, &mut cost)?;
            }
        }
        self.join(self.loops_.count())?;
        self.emit(order)
    }

    fn rotate<Cost: FnMut(u32, u32) -> Result<u64, BadAlloc>>(
        &mut self,
        l: u32,
        cost: &mut Cost,
    ) -> Result<(), BadAlloc> {
        self.run_.clear();
        let mut b = self.run_head_[l as usize];
        while b != self.side_head_[l as usize] {
            vector::push(&mut self.run_, b)?;
            b = self.next_[b as usize];
        }
        let k = self.run_.len() as u32;
        if !(2..=kMaxRotatedRun).contains(&k) {
            return Ok(());
        }
        let above = self.entering_[l as usize];
        let side = self.side_head_[l as usize];
        let before = |cost: &mut Cost, b, next| {
            if b == kNoBlock { Ok(0) } else { cost(b, next) }
        };
        let after = |chains: &Self, cost: &mut Cost, b| {
            cost(
                b,
                if side != kNoBlock {
                    side
                } else {
                    chains.below(l, b)
                },
            )
        };
        vector::assign(&mut self.link_cost_, k as usize, 0)?;
        let mut inside = 0u64;
        for i in 0..(k - 1) as usize {
            self.link_cost_[i] = cost(self.run_[i], self.run_[i + 1])?;
            inside = inside.wrapping_add(self.link_cost_[i]);
        }
        let wrap = cost(self.run_[(k - 1) as usize], self.run_[0])?;
        let mut best = inside
            .wrapping_add(before(cost, above, self.run_[0])?)
            .wrapping_add(after(self, cost, self.run_[(k - 1) as usize])?);
        let mut cut = 0;
        for j in 1..k as usize {
            if self.unit(l, self.run_[j - 1]) == self.unit(l, self.run_[j]) {
                continue;
            }
            let total = inside
                .wrapping_sub(self.link_cost_[j - 1])
                .wrapping_add(wrap)
                .wrapping_add(before(cost, above, self.run_[j])?)
                .wrapping_add(after(self, cost, self.run_[j - 1])?);
            if total < best {
                best = total;
                cut = j;
            }
        }
        if cut == 0 {
            return Ok(());
        }
        let whole = self.tail_[self.run_head_[l as usize] as usize];
        self.run_.rotate_left(cut);
        let last = if side != kNoBlock {
            whole
        } else {
            self.run_[(k - 1) as usize]
        };
        for i in 0..k as usize {
            self.prev_[self.run_[i] as usize] = if i != 0 { self.run_[i - 1] } else { kNoBlock };
            self.next_[self.run_[i] as usize] = if i + 1 < k as usize {
                self.run_[i + 1]
            } else {
                side
            };
        }
        if side != kNoBlock {
            self.prev_[side as usize] = self.run_[(k - 1) as usize];
        }
        self.run_head_[l as usize] = self.run_[0];
        self.head_[last as usize] = self.run_[0];
        self.tail_[self.run_[0] as usize] = last;
        Ok(())
    }
}
