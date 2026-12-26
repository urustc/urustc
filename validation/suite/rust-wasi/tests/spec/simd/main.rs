//! `v128` and its functions, for code that enables `simd128`.

use core::arch::wasm32::*;
use std::hint::black_box;

fn bytes(x: v128) -> [u8; 16] {
    unsafe { std::mem::transmute(x) }
}

#[target_feature(enable = "simd128")]
fn integers() {
    let a = black_box(i32x4(1, -2, i32::MAX, 4));
    let b = black_box(i32x4_splat(3));
    println!("{:x?}", bytes(i32x4_add(a, b)));
    println!("{:x?}", bytes(i32x4_mul(a, b)));
    println!("{:x?}", bytes(i32x4_shr(a, 1)));
    println!("{:x?}", bytes(u32x4_shr(a, 33)));
    println!("{:x?}", bytes(i32x4_max(a, b)));
    println!("{:x?}", bytes(i16x8_add_sat(a, a)));
    println!("{:x?}", bytes(u8x16_sub_sat(a, b)));
    println!("{:x?}", bytes(u8x16_avgr(a, b)));
    println!("{:x?}", bytes(i16x8_q15mulr_sat(a, b)));
    println!("{:x?}", bytes(i32x4_dot_i16x8(a, b)));
    println!("{:x?}", bytes(i64x2_extmul_low_i32x4(a, b)));
    println!("{:x?}", bytes(u16x8_extadd_pairwise_u8x16(a)));
    println!("{:x?}", bytes(u8x16_popcnt(a)));
    println!("{:x?}", bytes(i64x2_abs(a)));
    println!("{:x?}", bytes(i8x16_narrow_i16x8(a, b)));
    println!("{} {}", i32x4_bitmask(a), u8x16_bitmask(a));
    println!("{} {}", v128_any_true(a), i32x4_all_true(a));
    println!("{} {}", i16x8_extract_lane::<2>(a), u16x8_extract_lane::<3>(a));
    println!("{:x?}", bytes(i64x2_replace_lane::<1>(a, -1)));
}

#[target_feature(enable = "simd128")]
fn lanes() {
    let a = black_box(u8x16(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15));
    let b = black_box(u8x16_splat(100));
    println!("{:?}", bytes(u8x16_swizzle(a, u8x16_sub(u8x16_splat(17), a))));
    println!("{:?}", bytes(i8x16_shuffle::<0, 16, 1, 17, 2, 18, 3, 19, 15, 14, 13, 12, 31, 30, 29, 28>(a, b)));
    println!("{:?}", bytes(v128_bitselect(a, b, u8x16_gt(a, u8x16_splat(7)))));
    println!("{:?}", bytes(v128_andnot(a, u8x16_splat(1))));
    let mut memory = [0u8; 32];
    unsafe {
        v128_store(memory.as_mut_ptr().add(3).cast(), a);
        v128_store32_lane::<1>(b, memory.as_mut_ptr().add(20).cast());
        println!("{memory:?}");
        println!("{:?}", bytes(v128_load64_splat(memory.as_ptr().add(5).cast())));
        println!("{:?}", bytes(u16x8_load_extend_u8x8(memory.as_ptr().add(4))));
        println!("{:?}", bytes(v128_load32_zero(memory.as_ptr().add(9).cast())));
        println!("{:?}", bytes(v128_load8_lane::<5>(a, memory.as_ptr().add(20))));
    }
}

#[target_feature(enable = "simd128")]
fn floats() {
    let a = black_box(f32x4(1.5, -2.5, f32::NAN, 1e20));
    let b = black_box(f32x4(0.5, -0.0, 1.0, -1e20));
    let of = |x: v128| -> [f32; 4] { unsafe { std::mem::transmute(x) } };
    println!("{:?}", of(f32x4_mul(a, b)));
    println!("{:?}", of(f32x4_pmin(a, b)));
    println!("{:?}", of(f32x4_nearest(a)));
    println!("{:?}", of(f32x4_neg(b)));
    println!("{:?}", of(f32x4_demote_f64x2_zero(f64x2(1.25, 1e300))));
    println!("{:?}", bytes(i32x4_trunc_sat_f32x4(a)));
    println!("{:?}", bytes(u32x4_trunc_sat_f64x2_zero(f64x2(-1.0, 4e9))));
    println!("{:x?}", bytes(f32x4_lt(b, a)));
    println!("{:?}", of(f32x4_convert_u32x4(u32x4(1, u32::MAX, 0, 7))));
    println!("{:?}", f64x2_extract_lane::<1>(f64x2_sqrt(f64x2_div(f64x2_splat(9.0), f64x2(2.0, 4.0)))));
    println!("{}", f32x4_extract_lane::<0>(f32x4_max(a, b)));
}

#[target_feature(enable = "simd128")]
#[inline(never)]
fn sum(numbers: &[f32]) -> f32 {
    let (chunks, rest) = numbers.as_chunks::<4>();
    let mut total = f32x4_splat(0.0);
    for chunk in chunks {
        total = f32x4_add(total, unsafe { v128_load(chunk.as_ptr().cast()) });
    }
    let total: [f32; 4] = unsafe { std::mem::transmute(total) };
    total.iter().sum::<f32>() + rest.iter().sum::<f32>()
}

fn main() {
    // Nothing asks which features there are: a host refuses a module that has unknown ones.
    unsafe {
        integers();
        lanes();
        floats();
        println!("{}", sum(&(0..103u8).map(f32::from).collect::<Vec<_>>()));
    }
}
