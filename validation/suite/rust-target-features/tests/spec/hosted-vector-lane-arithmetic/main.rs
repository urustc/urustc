//! Vendor functions whose lanes have a rule of their own: the upper half of
//! a product, a rounded mean, a limit in place of a wrapped sum, or a sum
//! of neighbors.

use std::arch::x86_64::*;
use std::hint::black_box;
use std::mem::transmute;

/// The lanes where the rules show: the ends of each range among others.
const A: [i16; 16] = [
    -32768, 32767, -1, 0, 1, 300, -300, 255, 256, -129, 128, 127, -128, 2, 20000, -20000,
];
const B: [i16; 16] = [
    -32768, 32767, -1, 1, -32768, 7, 7, -255, 254, 129, -128, 1, -1, 0, 20000, -20000,
];

fn show(name: &str, vector: __m128i) {
    let lanes: [i16; 8] = unsafe { transmute(vector) };
    println!("{name:>8} {lanes:?}");
}

#[target_feature(enable = "avx")]
fn show_wide(name: &str, vector: __m256i) {
    let lanes: [i16; 16] = unsafe { transmute(vector) };
    println!("{name:>8} {lanes:?}");
}

fn baseline(a: __m128i, b: __m128i) {
    unsafe {
        show("upper", _mm_mulhi_epi16(a, b));
        show("unsigned", _mm_mulhi_epu16(a, b));
        show("whole", _mm_mul_epu32(a, b));
        show("bytes", _mm_avg_epu8(a, b));
        show("means", _mm_avg_epu16(a, b));
        show("signed", _mm_packs_epi16(a, b));
        show("narrow", _mm_packs_epi32(a, b));
        show("positive", _mm_packus_epi16(a, b));
        let (x, y) = (_mm_castsi128_ps(a), _mm_castsi128_pd(b));
        let signs = (_mm_movemask_ps(x), _mm_movemask_pd(y));
        println!("signs {:b} {signs:?}", _mm_movemask_epi8(a));
    }
}

#[target_feature(enable = "sse4.1,ssse3")]
fn neighbors(a: __m128i, b: __m128i) {
    show("sums", _mm_hadd_epi16(a, b));
    show("limited", _mm_hadds_epi16(a, b));
    show("words", _mm_hadd_epi32(a, b));
    show("apart", _mm_hsub_epi16(a, b));
    show("kept", _mm_hsubs_epi16(a, b));
    show("size", _mm_abs_epi16(a));
    show("sizes", _mm_abs_epi8(b));
    show("long", _mm_mul_epi32(a, b));
    show("positive", _mm_packus_epi32(a, b));
    let (x, y) = (_mm_cvtepi32_ps(a), _mm_cvtepi32_ps(b));
    show("floats", _mm_cvttps_epi32(_mm_hadd_ps(x, y)));
    show("by turns", _mm_cvttps_epi32(_mm_addsub_ps(x, y)));
}

/// Each half of a wide vector is on its own.
#[target_feature(enable = "avx2")]
fn wide(a: __m256i, b: __m256i) {
    show_wide("upper", _mm256_mulhi_epi16(a, b));
    show_wide("means", _mm256_avg_epu8(a, b));
    show_wide("signed", _mm256_packs_epi32(a, b));
    show_wide("sums", _mm256_hadds_epi16(a, b));
    show_wide("sizes", _mm256_abs_epi32(a));
    show_wide("whole", _mm256_mul_epu32(a, b));
    println!("signs {:b}", _mm256_movemask_epi8(b));
}

fn main() {
    let (a, b) = (black_box(A), black_box(B));
    for half in [0, 8] {
        let part = |lanes: &[i16; 16]| -> __m128i {
            unsafe { _mm_loadu_si128(lanes[half..].as_ptr().cast()) }
        };
        baseline(part(&a), part(&b));
        if is_x86_feature_detected!("sse4.1") && is_x86_feature_detected!("ssse3") {
            unsafe { neighbors(part(&a), part(&b)) };
        }
    }
    if is_x86_feature_detected!("avx2") {
        unsafe { wide(transmute(a), transmute(b)) };
    }
}
