//! Translation of dev/src/native/object/dwarf_scopes.h.
use super::dwarf_lines_h::Variable;
use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_debug_info_h::DebugLocal;
use super::lowir_instruction_h::kNoId;

pub struct DwarfScopes<'a> {
    pub(super) locals_: &'a [DebugLocal],
    pub(super) index_: FlatMap<u32, u32, Hash>,
    pub(super) scopes_: Vec<Scope>,
    pub(super) next_local_: Vec<u32>,
    pub(super) entering_: Vec<u32>,
    pub(super) variables_: Vec<Option<&'a Variable>>,
}
#[derive(Default)]
pub(super) struct Hash;
impl FlatMapHash<u32> for Hash {
    fn hash(&self, id: &u32) -> u64 {
        u64::from(*id)
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Range {
    pub begin: u32,
    pub end: u32,
}
pub(super) struct Scope {
    pub parent: u32,
    pub depth: u32,
    pub first_child: u32,
    pub next_child: u32,
    pub first_local: u32,
    pub start: u32,
    pub needed: bool,
    pub ranges: Vec<Range>,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            parent: 0,
            depth: 0,
            first_child: 0,
            next_child: 0,
            first_local: kNoId,
            start: 0,
            needed: false,
            ranges: Vec::new(),
        }
    }
}
impl Drop for DwarfScopes<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.variables_));
        drop(std::mem::take(&mut self.entering_));
        drop(std::mem::take(&mut self.next_local_));
        drop(std::mem::take(&mut self.scopes_));
        // The remaining index owner drops after the already emptied vectors.
    }
}
