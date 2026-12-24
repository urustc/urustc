//! Arithmetic on vectors of `f16`: each lane is computed and rounded as a single `f16` is.
#![feature(f16, portable_simd)]
use std::hint::black_box;
use std::simd::prelude::*;
use std::simd::{Simd, StdFloat, f16x4, f16x8};

fn bits<const N: usize>(lanes: Simd<f16, N>) -> [u16; N] {
    lanes.to_array().map(f16::to_bits)
}

fn main() {
    let a = black_box(f16x8::from_array([1.5, -2.25, 65504.0, 0.1, -0.0, 6.0, 1024.0, 3.0]));
    let b = black_box(f16x8::from_array([0.3, 7.0, 32.0, 0.2, 0.0, -1.5, 0.5, 3.0]));
    println!("{:04x?}", bits(a + b));
    println!("{:04x?}", bits(a - b));
    println!("{:04x?}", bits(a * b));
    println!("{:04x?}", bits(a / b));
    println!("{:04x?}", bits(b % f16x8::splat(0.7)));
    println!("{:04x?}", bits(a.mul_add(b, b)));
    println!("{:04x?} {:04x?}", bits(b.abs().sqrt()), bits(a.floor()));

    // Only the sign changes, a zero's and a NaN's too.
    let odd = black_box(f16x4::from_array([0.0, f16::from_bits(0x7d01), f16::from_bits(0xfe00), f16::NEG_INFINITY]));
    println!("{:04x?} {:04x?}", bits(-odd), bits(odd.abs()));

    // A NaN differs from everything and is not below anything.
    let c = black_box(f16x4::from_array([-0.0, 1.0, 2.0, f16::NEG_INFINITY]));
    println!("{:?} {:?}", odd.simd_eq(c).to_array(), odd.simd_ne(c).to_array());
    println!("{:?} {:?}", odd.simd_lt(c).to_array(), odd.simd_ge(c).to_array());

    // Each step of a sum is rounded: 2048 + 1 is 2048 again.
    let steps = black_box(f16x4::from_array([2048.0, 1.0, 1.0, 1.0]));
    println!("{:?} {:?}", steps.reduce_sum() as f32, a.reduce_product() as f32);
}
