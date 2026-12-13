//! Translation of dev/src/machine/ssa_segments.h.
use super::machine_ssa_liveness_h::SsaLiveness;
use crate::compat::{BadAlloc, sort, vector};

pub struct BlockSlots {
    pub entry: i32,
    pub edge_write: i32,
    pub multiple_successors: bool,
}

pub struct SsaSegments {
    last_: Vec<i32>,
    present_: Vec<u32>,
    transfer_: Vec<u32>,
    out_: Vec<u32>,
    seen_: Vec<u32>,
    epoch_: u32,
}

impl SsaSegments {
    pub fn new(blocks: u32) -> Result<Self, BadAlloc> {
        let blocks = blocks as usize;
        let mut seen = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut seen, blocks, 0));
        let mut out = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut out, blocks, 0));
        let mut transfer = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut transfer, blocks, 0));
        let mut last = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut last, blocks, 0));
        Ok(Self {
            last_: last,
            present_: Vec::new(),
            transfer_: transfer,
            out_: out,
            seen_: seen,
            epoch_: 0,
        })
    }

    pub fn begin(&mut self) {
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.present_.clear();
    }

    /// The row of `block` in the four per-block arrays. They share an
    /// extent set by new() and never resized. Check it before any effects.
    #[inline(always)]
    fn row(&self, block: u32) -> usize {
        let row = block as usize;
        assert!(row < self.seen_.len());
        debug_assert!(
            self.last_.len() == self.seen_.len()
                && self.transfer_.len() == self.seen_.len()
                && self.out_.len() == self.seen_.len()
        );
        row
    }

    #[inline(always)]
    fn define_row(&mut self, block: u32, row: usize) -> Result<(), BadAlloc> {
        let seen = &mut self.seen_[row];
        if *seen != self.epoch_ {
            *seen = self.epoch_;
            self.last_[row] = -1;
            crate::compat::cpp_try!(vector::push(&mut self.present_, block));
        }
        Ok(())
    }

    pub fn define(&mut self, block: u32) -> Result<(), BadAlloc> {
        let row = self.row(block);
        self.define_row(block, row)
    }

    pub fn read(&mut self, block: u32, at: i32) -> Result<(), BadAlloc> {
        let row = self.row(block);
        crate::compat::cpp_try!(self.define_row(block, row));
        let last = &mut self.last_[row];
        *last = (*last).max(at);
        Ok(())
    }

    pub fn transfer(&mut self, block: u32) -> Result<(), BadAlloc> {
        let row = self.row(block);
        crate::compat::cpp_try!(self.define_row(block, row));
        self.transfer_[row] = self.epoch_;
        Ok(())
    }

    pub fn live_out(&mut self, block: u32) -> Result<(), BadAlloc> {
        let row = self.row(block);
        crate::compat::cpp_try!(self.define_row(block, row));
        self.out_[row] = self.epoch_;
        Ok(())
    }

    pub fn emit(
        &mut self,
        walk: &SsaLiveness<'_>,
        definition: u32,
        written: i32,
        phi: bool,
        mut bounds: impl FnMut(u32) -> BlockSlots,
        mut save: impl FnMut(u32, i32, i32) -> Result<(), BadAlloc>,
    ) -> Result<(), BadAlloc> {
        sort::sort(&mut self.present_, |a, b| a < b);
        for &b in &self.present_ {
            let slots = bounds(b);
            let row = b as usize;
            let live = self.out_[row] == self.epoch_;
            let transfer = self.transfer_[row] == self.epoch_;
            let last = self.last_[row];
            let enters = walk.live_in(b);
            if phi && transfer && slots.multiple_successors && !live {
                if enters {
                    crate::compat::cpp_try!(save(b, slots.entry, slots.entry.max(last)));
                }
                continue;
            }
            if transfer && !live && enters {
                crate::compat::cpp_try!(save(b, slots.entry, slots.entry.max(last)));
                crate::compat::cpp_try!(save(b, slots.edge_write, slots.edge_write));
                continue;
            }
            let start = if enters {
                slots.entry
            } else if b == definition && !phi {
                written
            } else {
                slots.edge_write
            };
            let end = if live || transfer {
                slots.edge_write
            } else {
                last
            };
            crate::compat::cpp_try!(save(b, start, start.max(end)));
        }
        Ok(())
    }
}
