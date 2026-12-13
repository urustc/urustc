//! Translation of dev/src/machine/ssa_liveness.h.
use crate::compat::{BadAlloc, vector};

// Edge table contract. The three users (the x86-64 register and global
// allocators and the AArch64 lifetimes) pass the predecessor offset table of
// their block graph, and optionally its exception-edge table: `first` has one
// entry per block and one more, its entries never decrease and never exceed
// `preds.len()`, and every `preds` entry is a block. `marks_` gets one entry
// per block in new(). The blocks given to mark_entry, enter and live_in are
// blocks of that graph, and propagate adds only stored predecessors, so every
// block seen here is below the block count. The borrowed rows below follow
// the same offset pairs and visit the same predecessors as the source.
pub struct SsaLiveness<'a> {
    first_: &'a [u32],
    preds_: &'a [u32],
    exception_first_: Option<&'a [u32]>,
    exception_preds_: Option<&'a [u32]>,
    work_: Vec<u32>,
    marks_: Vec<u32>,
    epoch_: u32,
    budget_: u64,
    steps_: u64,
}

impl<'a> SsaLiveness<'a> {
    pub fn new(first: &'a [u32], preds: &'a [u32], items: u64) -> Result<Self, BadAlloc> {
        let mut marks = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut marks, first.len() - 1, 0));
        Ok(Self {
            first_: first,
            preds_: preds,
            exception_first_: None,
            exception_preds_: None,
            work_: Vec::new(),
            marks_: marks,
            epoch_: 0,
            budget_: items.wrapping_mul(64).wrapping_add(4096),
            steps_: 0,
        })
    }

    pub fn exception_edges(&mut self, first: &'a [u32], preds: &'a [u32]) {
        self.exception_first_ = Some(first);
        self.exception_preds_ = Some(preds);
    }

    pub fn begin(&mut self, uses: u32) {
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.steps_ = self.steps_.wrapping_add(u64::from(uses));
    }

    pub fn live_in(&self, block: u32) -> bool {
        self.marks_[block as usize] == self.epoch_
    }

    pub fn mark_entry(&mut self, block: u32) {
        self.marks_[block as usize] = self.epoch_;
    }

    pub fn enter(&mut self, block: u32) -> Result<(), BadAlloc> {
        // One place serves the test and the mark.
        let mark = &mut self.marks_[block as usize];
        if *mark != self.epoch_ {
            *mark = self.epoch_;
            crate::compat::cpp_try!(vector::push(&mut self.work_, block));
        }
        Ok(())
    }

    pub fn steps(&self) -> u64 {
        self.steps_
    }

    pub fn propagate(
        &mut self,
        definition: u32,
        mut live_out: impl FnMut(u32) -> Result<(), BadAlloc>,
    ) -> Result<bool, BadAlloc> {
        let mut visit = |walk: &mut Self, block: u32, first: &[u32], preds: &[u32]| {
            let &[begin, end] = first
                .array_windows::<2>()
                .nth(block as usize)
                .expect("predecessor offsets");
            walk.steps_ = walk.steps_.wrapping_add(u64::from(end - begin));
            // The block's predecessors (an empty or inverted range visits
            // nothing, as the counted loop did).
            let run: &[u32] = if begin < end {
                &preds[begin as usize..end as usize]
            } else {
                &[]
            };
            for &p in run {
                crate::compat::cpp_try!(live_out(p));
                if p != definition {
                    crate::compat::cpp_try!(walk.enter(p));
                }
            }
            Ok(())
        };
        while !self.work_.is_empty() && self.steps_ <= self.budget_ {
            let block = self.work_.pop().unwrap();
            crate::compat::cpp_try!(visit(self, block, self.first_, self.preds_));
            if let Some(first) = self.exception_first_ {
                crate::compat::cpp_try!(visit(self, block, first, self.exception_preds_.unwrap()));
            }
        }
        Ok(self.steps_ <= self.budget_)
    }
}
