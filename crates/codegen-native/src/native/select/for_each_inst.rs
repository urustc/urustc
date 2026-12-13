//! Translation of dev/src/native/select/for_each_inst.h.
#![forbid(unsafe_code)]
use super::function_selector_h::Selecting;
use super::lowir_instruction_h::InstId;
use crate::compat::indexed::{IndexSpace, ValidIdx};

impl<'q> Selecting<'q> {
    #[inline(always)]
    pub fn for_each_inst<E>(
        &mut self,
        mut f: impl FnMut(&mut Self, InstId, u32) -> Result<(), E>,
    ) -> Result<(), E> {
        let body = self.body();
        IndexSpace::with(body.instructions.len(), |insts| {
            self.for_each_inst_idx(insts, |this, id, b| f(this, id.raw(), b))
        })
    }

    #[inline(always)]
    pub(super) fn for_each_inst_idx<'inst, E>(
        &mut self,
        insts: IndexSpace<'inst>,
        mut f: impl FnMut(&mut Self, ValidIdx<'inst>, u32) -> Result<(), E>,
    ) -> Result<(), E> {
        let body = self.body();
        IndexSpace::with(body.blocks.len(), |blks| {
            let body_blocks = blks.slice(&body.blocks);
            let body_insts = insts.slice(&body.instructions);
            let mut b = 0u32;
            while (b as usize) < self.state_.blocks_.len() {
                let block = self.state_.blocks_[b as usize];
                if !block.reachable {
                    b = b.wrapping_add(1);
                    continue;
                }
                let mut i = body_blocks[blks.expect(block.id)].first;
                while let Some(id) = insts.next_link(i) {
                    f(self, id, b)?;
                    i = body_insts[id].next;
                }
                b = b.wrapping_add(1);
            }
            Ok(())
        })
    }
}
