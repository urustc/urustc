//! Every Arm64 processor multiplies and adds with one rounding and gives the
//! integral value of a float in four directions, so `mul_add` and `floor` need
//! neither a target feature nor the C library.

use std::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
fn fused(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}

#[unsafe(no_mangle)]
#[inline(never)]
fn fused_single(a: f32, b: f32, c: f32) -> f32 {
    a.mul_add(b, c)
}

#[unsafe(no_mangle)]
#[inline(never)]
fn rounded(x: f64) -> [f64; 4] {
    [x.floor(), x.ceil(), x.trunc(), x.round_ties_even()]
}

/// The value of a polynomial, whose coefficients begin with the highest.
#[inline(never)]
fn polynomial(coefficients: &[f64], x: f64) -> f64 {
    coefficients
        .iter()
        .fold(0.0, |sum, next| sum.mul_add(x, *next))
}

#[inline(never)]
fn roots(numbers: &mut [f32; 7]) {
    for number in numbers {
        *number = number.sqrt().mul_add(-2.0, 1.0);
    }
}

fn main() {
    // With two roundings the results would be 0.
    println!("{:e}", fused(0.1, 10.0, -1.0));
    println!("{:e}", fused_single(0.1, 10.0, -1.0));
    println!("{:e}", fused(1e200, 1e200, f64::NEG_INFINITY));
    println!("{}", fused(f64::INFINITY, 0.0, 1.0).is_nan());
    println!("{:?} {:?}", rounded(2.5), rounded(-0.5));
    println!("{}", polynomial(black_box(&[1.0, -3.0, 0.1, 7.25]), 1.7));
    let mut numbers = [0.0, 1.0, 2.0, 3.0, 4.0, 5.5, f32::INFINITY];
    roots(black_box(&mut numbers));
    println!("{numbers:?}");
}
