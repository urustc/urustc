//! Translation of dev/src/aarch64/abi.h.

pub use super::aarch64_abi_cpp::{classify, memory_value};

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    General,
    Simd,
    Stack,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Argument {
    pub bank: Bank,
    pub first: u32,
    pub pieces: u32,
    pub piece_bytes: u32,
    pub indirect: bool,
}

#[repr(C)]
pub struct Arguments {
    pub darwin: bool,
    pub general: u32,
    pub simd: u32,
    pub stack: u32,
}

impl Arguments {
    pub fn new(apple: bool) -> Self {
        Self {
            darwin: apple,
            general: 0,
            simd: 0,
            stack: 0,
        }
    }
}
