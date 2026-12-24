//! A value computed after an assembly statement may use a register that the
//! statement has written, also in the blocks that follow.
use std::arch::asm;

fn show(text: &str, holds: bool) {
    println!("{text}: {holds}");
}

/// The lowest bit of `input`, with other registers written on the way.
fn parity(input: u64) -> (u64, u64, bool) {
    let bit: u8;
    let (low, high): (u64, u64);
    // SAFETY: the statement touches only the registers it names.
    unsafe {
        asm!(
            "and cl, 1",
            "add rax, r8",
            "sub rdx, r8",
            inout("r8") 9u64 => _,
            in("rcx") input,
            inout("rax") 5u64 => low,
            inout("rdx") 60u64 => high,
            lateout("cl") bit,
            options(nomem, nostack),
        );
    }
    show("a bit is zero or one", bit == 0 || bit == 1);
    (low, high, bit == 0)
}

fn main() {
    println!("{:?}", parity(0x1234_5678_9abc_def2));
    println!("{:?}", parity(3));
}
