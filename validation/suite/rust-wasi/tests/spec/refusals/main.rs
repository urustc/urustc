//! What a program for WASI does not have. Each `cfg` adds one thing that is refused.

#[cfg(x86_module)]
use std::arch::x86_64::_mm_pause;
#[cfg(unix_module)]
use std::os::unix::fs::PermissionsExt as _;

#[cfg(x86_function)]
extern "sysv64" fn convention() {}

#[cfg(x86_feature)]
#[target_feature(enable = "sse2")]
fn feature() {}

#[cfg(atomic_feature)]
#[target_feature(enable = "atomics")]
fn feature() {}

#[cfg(assembly)]
fn assembly() {
    unsafe { std::arch::asm!("nop") }
}

#[cfg(numeric_function)]
fn numeric() -> f32 {
    std::arch::wasm32::f32_ceil(0.5)
}

#[cfg(wide_word)]
fn word(x: usize) -> u64 {
    unsafe { std::mem::transmute(x) }
}

#[cfg(wide_literal)]
const LARGE: usize = 0x1_0000_0000;

#[cfg(widened)]
fn widened(x: usize) -> u32 {
    x.into()
}

#[cfg(import_module)]
#[link(wasm_import_module = "env", name = "env", kind = "static")]
unsafe extern "C" {
    fn imported();
}

/// A feature of WebAssembly is one of the whole module: any function may call this one, and a
/// safe pointer may name it. The function itself still is no `Fn`.
#[target_feature(enable = "simd128")]
fn lanes(x: u8) -> u8 {
    use std::arch::wasm32::{u8x16_extract_lane, u8x16_splat};
    u8x16_extract_lane::<7>(u8x16_splat(x))
}

fn first(bytes: &[u8], of: impl Fn(u8) -> u8) -> u8 {
    of(bytes[0])
}

fn main() {
    println!("{}", lanes(9));
    let call: fn(u8) -> u8 = lanes;
    println!("{}", call(10));
    println!("{}", first(&[3, 4], |x| lanes(x)));
    #[cfg(function_item)]
    println!("{}", first(&[3, 4], lanes));
    #[cfg(wide_word)]
    println!("{}", word(1));
}
