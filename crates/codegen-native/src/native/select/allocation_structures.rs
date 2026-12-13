//! Translation of dev/src/native/select/allocation_structures.h.
use crate::compat::{BadAlloc, vector};

#[derive(Default)]
pub struct RangeOr {
    built_: usize,
    prefix_: Vec<u32>,
    suffix_: Vec<u32>,
    table_: Vec<u32>,
    chunks_: u32,
    levels_: u32,
}
impl RangeOr {
    const kChunk: u32 = 32;
    /// Publish a source binding before the first fallible resize, as before.
    /// The selector retains the actual source vector separately.
    pub fn build(&mut self, at: &[u32]) -> Result<(), BadAlloc> {
        self.built_ = 1;
        let n = at.len();
        vector::resize(&mut self.prefix_, n, 0)?;
        vector::resize(&mut self.suffix_, n, 0)?;
        self.chunks_ = (n.wrapping_add(Self::kChunk as usize - 1) / Self::kChunk as usize) as u32;
        self.levels_ = 1;
        while (1u32 << self.levels_) <= self.chunks_ {
            self.levels_ += 1;
        }
        vector::assign(
            &mut self.table_,
            (self.levels_ as usize).wrapping_mul(self.chunks_ as usize),
            0,
        )?;
        let chunk_len = Self::kChunk as usize;
        let chunks = self.chunks_ as usize;
        let data = at.chunks(chunk_len);
        let prefix = self.prefix_.chunks_mut(chunk_len);
        let suffix = self.suffix_.chunks_mut(chunk_len);

        // Each chunk supplies one aggregate to the first sparse-table row.
        for (((values, prefix), suffix), whole) in
            data.zip(prefix).zip(suffix).zip(&mut self.table_[..chunks])
        {
            let mut mask = 0;
            for (&value, out) in values.iter().zip(prefix) {
                mask |= value;
                *out = mask;
            }
            *whole = mask;
            mask = 0;
            for (&value, out) in values.iter().zip(suffix).rev() {
                mask |= value;
                *out = mask;
            }
        }
        for level in 1..self.levels_ {
            let row = level as usize * chunks;
            let half = 1usize << (level - 1);
            let active = chunks - 2 * half + 1;
            let (previous_rows, remaining_rows) = self.table_.split_at_mut(row);
            let prev = &previous_rows[row - chunks..];
            let result = &mut remaining_rows[..active];
            for ((&left, &right), out) in prev.iter().zip(&prev[half..]).zip(result) {
                *out = left | right;
            }
        }
        Ok(())
    }
    /// Query the current source bytes for a one-chunk demand and the last
    /// built prefix/suffix/table for a multi-chunk one. The supplied slice is
    /// reacquired from its owner for this one demand.
    pub fn query(&self, at: &[u32], first: i32, last: i32) -> u32 {
        if first > last || self.built_ == 0 {
            return 0;
        }
        if at.is_empty() {
            return 0;
        }
        let cf = first as u32 / Self::kChunk;
        let cl = last as u32 / Self::kChunk;
        if cf == cl {
            let mut mask = 0;
            for &value in &at[first as usize..=last as usize] {
                mask |= value;
            }
            return mask;
        }
        let mut mask = self.suffix_[first as usize] | self.prefix_[last as usize];
        if cl - cf > 1 {
            let length = cl - cf - 1;
            let level = 31 - length.leading_zeros();
            let row = level as usize * self.chunks_ as usize;
            mask |= self.table_[row + cf as usize + 1]
                | self.table_[row + cl as usize - (1usize << level)];
        }
        mask
    }
}
impl Drop for RangeOr {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.table_));
        drop(std::mem::take(&mut self.suffix_));
        drop(std::mem::take(&mut self.prefix_));
    }
}

pub use super::machine_register_pressure_h::PressureTree;
