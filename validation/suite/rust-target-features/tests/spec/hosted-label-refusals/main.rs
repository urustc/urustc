//! What the block of a `label` operand may be. Each `cfg` adds a mistake. The assembly names its
//! labels in comments, so that it is assembly for every target.

use std::arch::asm;

/// The block is no part of the `unsafe` block around the assembly.
#[cfg(unsafe_operation)]
fn mistake(pointer: *const u8) {
    unsafe { asm!("/* {} */", label { let _ = *pointer; }) }
}

/// Nor of the unsafe function.
#[cfg(unsafe_function)]
unsafe fn mistake(pointer: *const u8) {
    unsafe { asm!("/* {} */", label { let _ = *pointer; }) }
}

#[cfg(value)]
fn mistake() {
    unsafe { asm!("/* {} */", label { 5 }) }
}

/// The assembly has the type `()` here, not that of its block.
#[cfg(value_of_all)]
fn mistake() -> i32 {
    unsafe { asm!("/* {} */", label { 5 }, options(noreturn)) }
}

/// A tail that diverges has the type `()` too.
#[cfg(diverging_tail)]
fn mistake() -> i32 {
    unsafe { asm!("/* {} */", label { return 5 }, options(noreturn)) }
}

/// The end of the assembly is one more way out.
#[cfg(end_reached)]
fn mistake() -> i32 {
    unsafe { asm!("/* {} */", label { return 5; }) }
}

#[cfg(moved)]
fn mistake(text: String) -> String {
    unsafe { asm!("/* {} */", label { drop(text) }) }
    text
}

#[cfg(assigned_once)]
fn mistake() -> i32 {
    let value;
    unsafe { asm!("/* {} */", label { value = 1 }) }
    value
}

#[cfg(outputs)]
fn mistake() -> u64 {
    let value;
    unsafe { asm!("/* {} {} */", out(reg) value, label {}) }
    value
}

#[cfg(unused)]
fn mistake() {
    unsafe { asm!("", label {}) }
}

#[cfg(modifier)]
fn mistake() {
    unsafe { asm!("/* {:x} */", label {}) }
}

#[cfg(module)]
std::arch::global_asm!("/* {} */", label {});

#[cfg(no_block)]
fn mistake() {
    unsafe { asm!("/* {} */", label 5) }
}

/// Without a mistake: each block could be reached.
fn fine(text: String) -> i32 {
    let value;
    let nothing: () = unsafe {
        asm!("/* {} {} */", label { drop(text); return 1 }, label { let _ = unsafe { *(&raw const VALUE) }; })
    };
    value = 2;
    let _ = nothing;
    if value == 3 {
        unsafe { asm!("/* {} */", label { return 5; }, options(noreturn)) }
    }
    value
}

static VALUE: i32 = 7;

fn main() {
    println!("{}", fine(String::from("text")));
}
