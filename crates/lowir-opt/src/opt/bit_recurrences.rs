//! Translation of dev/src/opt/bit_recurrences.h.
use super::flat_map_h::FlatMap;
use super::lowir_instruction_h::{InstId, SymbolId, TempId};
use crate::compat::CppDefault;
use std::mem::MaybeUninit;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BitTableKey {
    pub polynomial: u64,
    pub width: u32,
    pub steps: u32,
    pub inverted: u32,
}

impl CppDefault for BitTableKey {
    fn cpp_default() -> MaybeUninit<Self> {
        // C++ default initialization leaves this scalar-only record unwritten.
        MaybeUninit::uninit()
    }
}

#[derive(Default)]
pub struct BitTableHash;

// One optimization unit owns this pool separately from FunctionContext. The
// context observes it through a nullable raw pointer, just as in passes.h.
#[repr(C)]
pub struct BitTablePool {
    pub tables: FlatMap<BitTableKey, SymbolId, BitTableHash>,
    pub remaining: u32,
    pub names: u32,
    pub candidates: Vec<InstId>,
    pub owned: Vec<InstId>,
    pub previous: Vec<InstId>,
    pub replacements: Vec<TempId>,
    pub internal: Vec<u32>,
    pub covered: Vec<u8>,
}

impl Default for BitTablePool {
    fn default() -> Self {
        Self {
            tables: FlatMap::new(),
            remaining: 4096,
            names: 0,
            candidates: Vec::new(),
            owned: Vec::new(),
            previous: Vec::new(),
            replacements: Vec::new(),
            internal: Vec::new(),
            covered: Vec::new(),
        }
    }
}

impl Drop for BitTablePool {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order; tables drops last.
        drop(std::mem::take(&mut self.covered));
        drop(std::mem::take(&mut self.internal));
        drop(std::mem::take(&mut self.replacements));
        drop(std::mem::take(&mut self.previous));
        drop(std::mem::take(&mut self.owned));
        drop(std::mem::take(&mut self.candidates));
    }
}
