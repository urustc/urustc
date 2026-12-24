//! Fused multiply-add rounds once. A function that enables `fma` has an
//! instruction for it, for one lane or for eight, and `f32::mul_add` gives
//! the same value where there is none.

use std::arch::x86_64::*;
use std::hint::black_box;

/// `e` to the power of `x`, by a polynomial after the range reduction.
#[target_feature(enable = "avx,avx2,fma")]
fn exp_lanes(x: __m256) -> __m256 {
    let inverse = _mm256_set1_ps(std::f32::consts::LOG2_E);
    let n = _mm256_round_ps::<{ _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC }>(
        _mm256_mul_ps(x, inverse),
    );
    let rest = _mm256_fnmadd_ps(n, _mm256_set1_ps(0.693_359_4), x);
    let rest = _mm256_fnmadd_ps(n, _mm256_set1_ps(-2.121_944_4e-4), rest);
    let mut p = _mm256_set1_ps(COEFFICIENTS[0]);
    for &c in &COEFFICIENTS[1..] {
        p = _mm256_fmadd_ps(p, rest, _mm256_set1_ps(c));
    }
    let power = _mm256_add_epi32(_mm256_cvtps_epi32(n), _mm256_set1_epi32(127));
    _mm256_mul_ps(p, _mm256_castsi256_ps(_mm256_slli_epi32::<23>(power)))
}

const COEFFICIENTS: [f32; 6] = [1. / 120., 1. / 24., 1. / 6., 0.5, 1., 1.];

fn exp_one(x: f32) -> f32 {
    let n = (x * std::f32::consts::LOG2_E).round_ties_even();
    let rest = (-n).mul_add(0.693_359_4, x);
    let rest = (-n).mul_add(-2.121_944_4e-4, rest);
    let p = COEFFICIENTS[1..]
        .iter()
        .fold(COEFFICIENTS[0], |p, &c| p.mul_add(rest, c));
    p * f32::from_bits(((n as i32 + 127) as u32) << 23)
}

/// Sums of products kept in the place of the addend.
#[target_feature(enable = "avx,fma")]
fn dot_lanes(x: &[f32], y: &[f32]) -> [f32; 8] {
    let mut sum = _mm256_setzero_ps();
    for (x, y) in x.chunks_exact(8).zip(y.chunks_exact(8)) {
        let (x, y) = unsafe { (_mm256_loadu_ps(x.as_ptr()), _mm256_loadu_ps(y.as_ptr())) };
        sum = _mm256_fmadd_ps(x, y, sum);
    }
    lanes(sum)
}

#[target_feature(enable = "avx")]
fn lanes(v: __m256) -> [f32; 8] {
    let mut out = [0.0; 8];
    unsafe { _mm256_storeu_ps(out.as_mut_ptr(), v) };
    out
}

/// Every operand is used again, and the last of them is a constant.
#[target_feature(enable = "fma")]
fn scalars(a: f64, b: f64, c: f32) -> (f64, f64, f32) {
    let first = a.mul_add(b, -1.0);
    let second = first.mul_add(first, a * b);
    (first, second, c.mul_add(c, 0.25))
}

fn main() {
    // 1 + 2^-30 squared needs 61 bits: a rounded product loses the last.
    let near = black_box(1.0 + f64::EPSILON * 4_194_304.0);
    println!("{:e} {:e}", near.mul_add(near, -1.0), near * near - 1.0);

    let x: Vec<f32> = (0..64).map(|i| (i as f32 - 40.0) * 0.37).collect();
    let y: Vec<f32> = (0..64).map(|i| 1.0 / (i as f32 + 1.0)).collect();
    let mut sums = [0.0f32; 8];
    for (i, (x, y)) in x.iter().zip(&y).enumerate() {
        sums[i % 8] = x.mul_add(*y, sums[i % 8]);
    }
    let powers: Vec<f32> = x.iter().map(|&x| exp_one(x)).collect();
    println!("{sums:?}\n{:?}", &powers[36..44]);

    let mut agree = true;
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        unsafe {
            agree &= dot_lanes(&x, &y) == sums;
            for (x, power) in x.chunks_exact(8).zip(powers.chunks_exact(8)) {
                agree &= lanes(exp_lanes(_mm256_loadu_ps(x.as_ptr()))) == power;
            }
            let (first, second, third) = scalars(near, near, 1.5);
            agree &= first == near.mul_add(near, -1.0);
            agree &= second == first.mul_add(first, near * near) && third == 2.5;
        }
    }
    println!("{agree}");
}
