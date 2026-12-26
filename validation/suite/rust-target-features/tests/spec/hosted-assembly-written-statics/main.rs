//! Statics whose only writers are assembly: a module's, a naked function's and that inside an
//! ordinary function. No load of one is a constant.

use std::arch::{asm, global_asm, naked_asm};

static mut MODULE: u64 = 1;
static mut NAKED: u64 = 2;
static mut INSIDE: u64 = 3;
static UNTOUCHED: u64 = 4;

global_asm!(
    ".globl set_module",
    "set_module:",
    "mov qword ptr [rip + {module}], rdi",
    "ret",
    module = sym MODULE,
);

unsafe extern "C" {
    safe fn set_module(value: u64);
}

#[unsafe(naked)]
extern "C" fn set_naked(value: u64) {
    naked_asm!("mov qword ptr [rip + {naked}], rdi", "ret", naked = sym NAKED)
}

fn set_inside(value: u64) {
    unsafe { asm!("mov qword ptr [rip + {inside}], {value}", inside = sym INSIDE, value = in(reg) value) }
}

fn values() -> [u64; 4] {
    unsafe { [MODULE, NAKED, INSIDE, UNTOUCHED] }
}

fn main() {
    let first = values();
    set_module(10);
    set_naked(20);
    set_inside(30);
    println!("{first:?} {:?}", values());
}
