//! Vectors of `f16`. A shuffle, a selection or a splat moves the lanes, and a cast converts each lane as the scalar cast
//! does. A function that enables `f16c` widens and narrows with one instruction, with the same results.
#![feature(f16, portable_simd)]
use std::arch::x86_64::*;
use std::mem::transmute;
use std::simd::prelude::*;
use std::simd::{Mask, Simd, f16x4, f16x8, simd_swizzle};

// One, the least subnormal, the greatest finite value and infinity, then their opposites.
const BITS: [u16; 8] = [0x3c00, 1, 0x7bff, 0x7c00, 0xbc00, 0x8001, 0xfbff, 0xfc00];

#[target_feature(enable = "f16c")]
fn widened(lanes: f16x8) -> ([f32; 8], [f32; 4]) {
    // The second takes four lanes of a register of eight.
    unsafe { (transmute(_mm256_cvtph_ps(transmute(lanes))), transmute(_mm_cvtph_ps(transmute(lanes)))) }
}

#[target_feature(enable = "f16c")]
fn narrowed(lanes: f32x8) -> f16x8 {
    lanes.cast()
}

fn bits<const N: usize>(lanes: Simd<f16, N>) -> [u16; N] {
    lanes.to_array().map(f16::to_bits)
}

fn main() {
    let lanes = f16x8::from_array(BITS.map(f16::from_bits));
    let wide = lanes.cast::<f32>();
    println!("{:?}", wide.to_array());
    let (eight, four) = unsafe { widened(lanes) };
    println!("{} {}", eight == wide.to_array(), four == wide.to_array()[..4]);

    // Halfway between two values, the even one; past the greatest value, infinity.
    let single = f32x8::from_array([1.0004883, 1.0014648, 65519.99, 65520.0, 2.9802322e-8, 8.9e-8, -0.0, 0.1]);
    println!("{:04x?}", bits(single.cast::<f16>()));
    println!("{}", bits(unsafe { narrowed(single) }) == bits(single.cast::<f16>()));
    println!("{:?} {:?}", lanes.cast::<i32>().to_array(), bits(i32x4::from_array([1, 2049, -70000, 0]).cast::<f16>()));

    let picked: f16x4 = simd_swizzle!(lanes, [7, 0, 3, 3]);
    let every_other = Mask::<i16, 4>::from_array([true, false, true, false]);
    println!("{:04x?} {:04x?}", bits(picked), bits(every_other.select(picked, f16x4::splat(1.5))));
}
