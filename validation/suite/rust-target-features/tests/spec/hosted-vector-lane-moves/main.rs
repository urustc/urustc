//! The vendor functions that move, join and convert the lanes of vectors.
//! Each has a lane-by-lane meaning, whatever instructions give it.

use std::arch::x86_64::*;
use std::hint::black_box;
use std::mem::transmute;

type Bytes = [u8; 16];
type Wide = [u8; 32];

/// Bytes that differ, with both signs among them.
fn numbered<const N: usize>(first: u8) -> [u8; N] {
    std::array::from_fn(|at| first.wrapping_add((37 * at) as u8))
}

fn print(name: &str, bytes: &[u8]) {
    print!("{name:>10}");
    bytes.iter().for_each(|byte| print!(" {byte:02x}"));
    println!();
}

fn show(name: &str, vector: __m128i) {
    print(name, &unsafe { transmute::<_, Bytes>(vector) });
}

#[target_feature(enable = "avx")]
fn show_wide(name: &str, vector: __m256i) {
    print(name, &unsafe { transmute::<_, Wide>(vector) });
}

/// What every x86-64 processor has.
fn baseline(a: Bytes, b: Bytes) {
    unsafe {
        let (a, b): (__m128i, __m128i) = (transmute(a), transmute(b));
        show("left", _mm_bslli_si128::<5>(a));
        show("right", _mm_bsrli_si128::<11>(a));
        show("bytes", _mm_unpackhi_epi8(a, b));
        show("halves", _mm_unpacklo_epi64(a, b));
        show("words", _mm_shuffle_epi32::<0b00_11_01_10>(a));
        show("low", _mm_shufflelo_epi16::<0b01_00_11_10>(a));
        show("high", _mm_shufflehi_epi16::<0b11_11_00_01>(a));
        let (x, y) = (_mm_castsi128_ps(a), _mm_castsi128_ps(b));
        let floats = _mm_shuffle_ps::<0b10_01_11_00>(x, y);
        show("floats", _mm_castps_si128(floats));
        show("lowest", _mm_castps_si128(_mm_move_ss(x, y)));
        show("signed", _mm_packs_epi32(a, b));
        show("unsigned", _mm_packus_epi16(a, b));
        show("set", _mm_insert_epi16::<3>(a, -2));
        let got = (_mm_extract_epi16::<6>(a), _mm_cvtsi128_si64(b));
        println!("got {got:x?}");
    }
}

#[target_feature(enable = "sse4.1,ssse3")]
fn later(a: Bytes, b: Bytes) {
    unsafe {
        let (a, b): (__m128i, __m128i) = (transmute(a), transmute(b));
        show("joined", _mm_alignr_epi8::<6>(a, b));
        show("blend", _mm_blend_epi16::<0b0110_1001>(a, b));
        show("eighths", _mm_cvtepi8_epi64(a));
        show("quarters", _mm_cvtepu8_epi32(a));
        show("signs", _mm_cvtepi16_epi32(b));
        show("byte", _mm_insert_epi8::<13>(a, 0x55));
        show("eight", _mm_insert_epi64::<1>(a, 0x1234_5678));
        show("packed", _mm_packus_epi32(a, b));
        println!("got {:x} {:x}", _mm_extract_epi8::<9>(a), _mm_extract_epi32::<2>(b));
    }
}

/// The lanes of a wide vector move within its halves, but for the last ones
/// here.
#[target_feature(enable = "avx2")]
fn wide(a: Wide, b: Wide) {
    unsafe {
        let (a, b): (__m256i, __m256i) = (transmute(a), transmute(b));
        show_wide("joined", _mm256_alignr_epi8::<9>(a, b));
        show_wide("blend", _mm256_blend_epi32::<0b1100_0101>(a, b));
        show_wide("bytes", _mm256_unpacklo_epi8(a, b));
        show_wide("signed", _mm256_packs_epi16(a, b));
        show_wide("across", _mm256_permute4x64_epi64::<0b01_11_00_10>(a));
        show_wide("swapped", _mm256_permute2x128_si256::<0x21>(a, b));
        show_wide("longer", _mm256_cvtepi8_epi32(_mm256_castsi256_si128(b)));
        show("upper", _mm256_extracti128_si256::<1>(a));
    }
}

fn main() {
    baseline(black_box(numbered(3)), black_box(numbered(200)));
    if is_x86_feature_detected!("sse4.1") && is_x86_feature_detected!("ssse3") {
        unsafe { later(black_box(numbered(3)), black_box(numbered(200))) };
    }
    if is_x86_feature_detected!("avx2") {
        unsafe { wide(black_box(numbered(11)), black_box(numbered(90))) };
    }
}
