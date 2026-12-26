//! Functions that are assembly alone, and the frame of a module's assembly that unwinding
//! goes through.

use std::arch::{global_asm, naked_asm};
use std::panic::{catch_unwind, resume_unwind};

#[unsafe(naked)]
extern "C" fn scaled(value: u64) -> u64 {
    naked_asm!("lsl x0, x0, #{shift}", "ret", shift = const 3)
}

#[repr(C)]
struct Words([u64; 3]);

/// The place of a large result is in `x8`.
#[unsafe(naked)]
extern "C" fn registers(a: u64, b: f64) -> Words {
    naked_asm!(
        "fmov x9, d0",
        "stp x0, x9, [x8]",
        "str x8, [x8, #16]",
        "ret"
    )
}

/// Keeps `x19` and the frame, and calls Rust.
#[unsafe(naked)]
extern "C-unwind" fn both(value: u64, call: extern "C-unwind" fn(u64) -> u64) -> u64 {
    naked_asm!(
        ".cfi_startproc",
        "stp x29, x30, [sp, #-32]!",
        ".cfi_def_cfa_offset 32",
        ".cfi_offset x29, -32",
        ".cfi_offset x30, -24",
        "stp x19, x20, [sp, #16]",
        ".cfi_offset x19, -16",
        ".cfi_offset x20, -8",
        "mov x29, sp",
        ".cfi_def_cfa x29, 32",
        "mov x19, x0",
        "mov x20, x1",
        "blr x20",
        "add x19, x19, x0",
        "mov x0, x19",
        "blr x20",
        "add x0, x0, x19",
        "ldp x19, x20, [sp, #16]",
        "ldp x29, x30, [sp], #32",
        ".cfi_def_cfa sp, 0",
        ".cfi_restore x19",
        ".cfi_restore x20",
        ".cfi_restore x29",
        ".cfi_restore x30",
        "ret",
        ".cfi_endproc",
    )
}

extern "C-unwind" fn increased(value: u64) -> u64 {
    if value > 100 {
        resume_unwind(Box::new(value));
    }
    value + 1
}

/// The text may ask for an extension itself.
#[unsafe(naked)]
extern "C" fn checksum(state: u32, word: u64) -> u32 {
    naked_asm!(
        ".arch_extension crc",
        "crc32cx w0, w0, x1",
        "ret",
        ".arch_extension nocrc"
    )
}

#[unsafe(naked)]
extern "C" fn jumped(value: u64) -> u64 {
    naked_asm!("b {}", sym scaled)
}

global_asm!(
    ".pushsection .text.squares,\"ax\",@progbits",
    ".globl square",
    ".type square, @function",
    "square: // of `x0`",
    "mul x0, x0, x0",
    "ret",
    ".size square, . - square",
    ".popsection",
    ".pushsection .rodata.answer,\"a\",@progbits",
    ".p2align 3",
    ".globl ANSWER",
    "ANSWER: .xword {answer}",
    ".popsection",
    answer = const 6 * 7,
);

unsafe extern "C" {
    safe fn square(value: u64) -> u64;
    safe static ANSWER: u64;
}

struct Noted(&'static str);

impl Drop for Noted {
    fn drop(&mut self) {
        println!("left {}", self.0);
    }
}

fn main() {
    println!("{} {} {}", scaled(5), jumped(6), square(12));
    let Words([a, b, place]) = registers(9, 0.5);
    println!("{a} {b:x} {} {ANSWER}", place != 0);
    println!("{}", both(20, increased));
    let caught = catch_unwind(|| {
        let _noted = Noted("the caller of assembly");
        both(70, increased)
    });
    println!(
        "{:?}",
        caught.map_err(|value| *value.downcast::<u64>().unwrap())
    );
    println!("{:x}", checksum(!0, 0x0123_4567_89ab_cdef));
}
