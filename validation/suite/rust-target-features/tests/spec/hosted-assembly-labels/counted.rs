//! Functions that are compiled in the crate that uses them.
#![feature(asm_goto_with_outputs)]

use std::arch::asm;

/// One block for each type, with labels of its own.
pub fn count<const N: usize>() -> usize {
    let mut left = N;
    loop {
        unsafe {
            asm!("sub {}, 1", "jb {done}", inout(reg) left, done = label {
                // The value has wrapped around.
                return N.wrapping_sub(left.wrapping_add(1));
            });
        }
    }
}
