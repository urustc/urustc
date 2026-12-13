//! Translation of dev/src/opt/phi_equivalence.h.
use super::lowir_instruction_h::*;

#[derive(Default)]
pub struct PhiComparison {
    pub(crate) pred_input: Vec<Value>,
    pub(crate) pred_stamp: Vec<u32>,
    pub(crate) stamp: u32,
}
impl Drop for PhiComparison {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.pred_stamp));
        drop(std::mem::take(&mut self.pred_input));
    }
}
// C++ declarations are reexports; their bodies retain the implementation mapping.
pub use super::phi_equivalence_cpp::{
    convert_matching_phis, derive_matching_phis, diamond_at, phi_count, phi_signature,
    retype_copy_phis, same_computation, write_free,
};

pub struct Diamond {
    pub head: BlockId,
    pub on_true: BlockId,
    pub on_false: BlockId,
    pub merge: BlockId,
    pub condition: Value,
}
impl Default for Diamond {
    fn default() -> Self {
        Self {
            head: kNoId,
            on_true: kNoId,
            on_false: kNoId,
            merge: kNoId,
            condition: Value::none(),
        }
    }
}
pub struct QuietBlocks<'a> {
    pub block_of: &'a Vec<BlockId>,
    pub blocks: [BlockId; 5],
}
impl QuietBlocks<'_> {
    pub fn holds(&self, inst: InstId) -> bool {
        let b = if (inst as usize) < self.block_of.len() {
            self.block_of[inst as usize]
        } else {
            kNoId
        };
        for q in self.blocks {
            if b != kNoId && b == q {
                return true;
            }
        }
        false
    }
}
