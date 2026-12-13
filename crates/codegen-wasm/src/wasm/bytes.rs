//! Translation of dev/src/wasm/bytes.h.
use crate::compat::{BadAlloc, vector};

pub use super::wasm_bytes_cpp::validate_name;

#[derive(Default)]
pub struct Bytes {
    pub data: Vec<u8>,
}

impl Bytes {
    pub fn byte(&mut self, value: u8) -> Result<(), BadAlloc> {
        vector::push(&mut self.data, value)
    }
}
