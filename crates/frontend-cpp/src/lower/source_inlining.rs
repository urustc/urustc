//! Translation of dev/src/lower/source_inlining.h.
#![forbid(unsafe_code)]
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_types_h::VectorOp;

#[derive(Default)]
pub(super) struct Hash;
impl FlatMapHash<u32> for Hash {
    fn hash(&self, value: &u32) -> u64 {
        value.wrapping_mul(0x9e3779b9) as u64
    }
}

// Reverse physical member order preserves C++ reverse member destruction.
// Program access is passed per call via `&ProgramHandle<'_>`.
pub struct SourceInlining {
    pub(super) vectors_: Vec<(SymbolId, VectorOp)>,
    pub(super) deferred_: Vec<SymbolId>,
    pub(super) annotated_: Vec<SymbolId>,
    pub(super) substitution_only_: FlatMap<SymbolId, bool, Hash>,
    pub(super) required_: FlatMap<SymbolId, SymbolId, Hash>,
    pub(super) aliases_: bool,
    pub(super) immediate_guard_: SymbolId,
}
impl Default for SourceInlining {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceInlining {
    pub fn new() -> Self {
        Self {
            immediate_guard_: kNoId,
            aliases_: false,
            required_: FlatMap::new(),
            substitution_only_: FlatMap::new(),
            annotated_: Vec::new(),
            deferred_: Vec::new(),
            vectors_: Vec::new(),
        }
    }
    pub fn immediate_guard_id(&self) -> SymbolId {
        self.immediate_guard_
    }
    pub fn deferred(&self) -> &Vec<SymbolId> {
        &self.deferred_
    }
    pub fn vectors(&self) -> &Vec<(SymbolId, VectorOp)> {
        &self.vectors_
    }
}
