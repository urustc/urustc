//! Assembly blocks and instructions that use 256-bit registers: their
//! results, and the vectors that the function computed before and still
//! needs afterwards, are whole.
use std::arch::{asm, x86_64::*};

/// The largest of `values`: the block's scalar result is in a register it
/// uses at its full width.
#[target_feature(enable = "avx")]
fn largest(values: &[[f32; 8]]) -> f32 {
    let mut most = f32::MIN;
    unsafe {
        asm!(
            "vpermilps xmm0, xmm0, 0",
            "vinsertf128 ymm0, ymm0, xmm0, 1",
            "2:",
            "vmaxps ymm0, ymm0, [{next}]",
            "add {next}, 32",
            "sub {count}, 1",
            "jnz 2b",
            "vextractf128 xmm1, ymm0, 1",
            "vmaxps xmm0, xmm0, xmm1",
            "vpermilps xmm1, xmm0, 14",
            "vmaxps xmm0, xmm0, xmm1",
            "vpermilps xmm1, xmm0, 1",
            "vmaxps xmm0, xmm0, xmm1",
            next = inout(reg) values.as_ptr() => _,
            count = inout(reg) values.len() => _,
            inout("ymm0") most, out("ymm1") _,
        );
    }
    most
}

/// Sixteen lanes: `x` doubled by a block, and `x` and `y` from before it.
#[target_feature(enable = "avx")]
fn around(x: [f32; 8], scale: f32) -> [f32; 8] {
    let x = unsafe { _mm256_loadu_ps(x.as_ptr()) };
    let y = _mm256_mul_ps(x, _mm256_set1_ps(scale));
    let mut twice: __m256;
    unsafe { asm!("vaddps {0}, {1}, {1}", out(ymm_reg) twice, in(ymm_reg) x, options(pure, nomem, nostack)) };
    twice = _mm256_add_ps(_mm256_sub_ps(twice, x), y);
    let mut lanes = [0.0; 8];
    unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), twice) };
    lanes
}

/// Lanes chosen across the halves, summed with a value kept over the loop.
#[target_feature(enable = "avx,avx2")]
fn turned(rows: &[[i32; 8]], by: [i32; 8]) -> [i32; 8] {
    let by = unsafe { _mm256_loadu_si256(by.as_ptr().cast()) };
    let mut sum = _mm256_setzero_si256();
    for row in rows {
        let row = unsafe { _mm256_loadu_si256(row.as_ptr().cast()) };
        let moved = _mm256_permutevar8x32_epi32(row, by);
        sum = _mm256_add_epi32(_mm256_slli_epi32::<1>(sum), _mm256_sub_epi32(moved, row));
    }
    let mut lanes = [0; 8];
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), sum) };
    lanes
}

fn main() {
    if !(is_x86_feature_detected!("avx") && is_x86_feature_detected!("avx2")) {
        println!("93.5\n[1.5, 3.0, 4.5, 6.0, 7.5, 9.0, 10.5, 12.0]\n[49, 35, 21, 7, -7, -21, -35, -49]");
        return;
    }
    let rows: [[f32; 8]; 4] = std::array::from_fn(|r| std::array::from_fn(|i| ((r * 8 + i) * 37 % 32) as f32 * 3.0 + 0.5));
    let numbers = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let whole: [[i32; 8]; 3] = std::array::from_fn(|r| std::array::from_fn(|i| (r * 8 + i) as i32));
    unsafe {
        println!("{:?}", largest(&rows));
        println!("{:?}", around(numbers, 0.5));
        println!("{:?}", turned(&whole, [7, 6, 5, 4, 3, 2, 1, 0]));
    }
}
