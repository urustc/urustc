//! Translation of dev/src/opt/reader_counts.h.
use super::function_ir_h::unlink_after;
use super::lowir_instruction_h::{BlockId, InstId, TempId, kNoId};
use super::lowir_program_h::FunctionBody;
use super::reader_counts_cpp::Tally;
use crate::compat::{BadAlloc, owned::Owned, vector};
use std::convert::Infallible;

pub struct ReaderCounts {
    pub(super) tally: Option<Owned<Tally>>,
}

// Fields drop in declaration order in Rust, the reverse of C++.
pub(super) struct Reports {
    pub(super) marker: InstId,
    pub(super) replaced: Vec<TempId>,
    pub(super) removed: Vec<InstId>,
    pub(super) edited: Vec<InstId>,
}

impl ReaderCounts {
    pub(super) fn new() -> Self {
        Self { tally: None }
    }

    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }

    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }

    pub(super) fn edited(&mut self, id: InstId) -> Result<(), BadAlloc> {
        if let Some(tally) = &mut self.tally {
            let reports = tally.get_mut().reports();
            vector::push(&mut reports.edited, id)?;
        }
        Ok(())
    }

    pub(super) fn unlink(
        &mut self,
        body: &mut FunctionBody,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<(), BadAlloc> {
        if let Some(tally) = &mut self.tally {
            let reports = tally.get_mut().reports();
            vector::push(&mut reports.removed, id)?;
            if id == reports.marker {
                reports.marker = prev;
            }
        }
        unlink_after(body, block, prev, id);
        Ok(())
    }

    pub(super) fn replaced(&mut self, temp: TempId) -> Result<(), BadAlloc> {
        if let Some(tally) = &mut self.tally {
            let reports = tally.get_mut().reports();
            vector::push(&mut reports.replaced, temp)?;
        }
        Ok(())
    }
}

impl Drop for ReaderCounts {
    fn drop(&mut self) {
        if self.tally.is_some() {
            self.release();
        }
    }
}
