//! Translation of dev/src/wasm/object_places.h.
use super::lowir_instruction_h::kNoId;

pub use super::wasm_object_places_cpp::plan_object_places;

// A by-value argument reaches the callee in a writable caller-owned copy.
// The result object is caller-owned storage reached only by the callee during the call.
pub struct ObjectPlaces {
    pub parameter_of: Vec<u32>,
    pub result: u32,
    pub argument: Vec<u8>,
    pub slot_of: Vec<u32>,
    pub target: Vec<u8>,
}

impl Default for ObjectPlaces {
    fn default() -> Self {
        Self {
            parameter_of: Vec::new(),
            result: kNoId,
            argument: Vec::new(),
            slot_of: Vec::new(),
            target: Vec::new(),
        }
    }
}

impl ObjectPlaces {
    pub fn shared(&self, slot: u32) -> bool {
        self.parameter_of[slot as usize] != kNoId
            || slot == self.result
            || self.target[slot as usize] != 0
    }
}
