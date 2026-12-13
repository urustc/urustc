//! Translation of dev/src/lowir/local_names.h.

use super::flat_map_h::{FlatMap, FlatMapHash};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{FunctionBody, Program};
use crate::compat::byte_string::ByteString;

// Spells the presentation names of one function body's locals at a time.
pub struct LocalNames<'a> {
    pub(super) program_: &'a Program,
    pub(super) body_: Option<&'a FunctionBody>,
    pub(super) slot_ordinals_: Vec<u32>,
    pub(super) temp_ordinals_: Vec<u32>,
    pub(super) values_: Taken,
    pub(super) blocks_: Taken,
    pub(super) scratch_: ByteString,
}

impl<'a> LocalNames<'a> {
    /// Complete reset successfully before body naming. After a failed reset
    /// the source leaves incomplete maps or ordinals, whose queries have no
    /// defined source behavior; the writer destroys this observer instead.
    pub fn new(program: &'a Program) -> Self {
        Self {
            program_: program,
            body_: None,
            slot_ordinals_: Vec::new(),
            temp_ordinals_: Vec::new(),
            values_: Taken {
                any: false,
                names: FlatMap::new(),
            },
            blocks_: Taken {
                any: false,
                names: FlatMap::new(),
            },
            scratch_: ByteString::new(),
        }
    }
}

#[derive(Default)]
pub(super) struct NameHash;
impl FlatMapHash<NameId> for NameHash {
    fn hash(&self, name: &NameId) -> u64 {
        *name as u64
    }
}

// Maps are cleared only on the first relevant explicit name after reset.
pub(super) struct Taken {
    pub(super) any: bool,
    pub(super) names: FlatMap<NameId, u8, NameHash>,
}

impl Drop for LocalNames<'_> {
    fn drop(&mut self) {
        // Release members at the original owner boundary, in C++ reverse order.
        drop(std::mem::replace(&mut self.scratch_, ByteString::new()));
        drop(std::mem::replace(&mut self.blocks_.names, FlatMap::new()));
        drop(std::mem::replace(&mut self.values_.names, FlatMap::new()));
        drop(std::mem::take(&mut self.temp_ordinals_));
        drop(std::mem::take(&mut self.slot_ordinals_));
    }
}
