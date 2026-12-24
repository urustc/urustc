//! AVX compares lanes by 32 predicates. The SSE instruction has only the
//! first eight, so the others need exchanged operands or two comparisons.

use std::arch::x86_64::*;
use std::cmp::Ordering;

const VALUES: [f32; 8] = [1.0, -1.0, 0.0, -0.0, f32::NAN, f32::INFINITY, 2.5, 1e-40];

/// What predicate `p` says about two lanes. Past 15 the predicates repeat
/// and differ only in the NaNs they signal.
fn holds(p: i32, a: f64, b: f64) -> bool {
    let order = a.partial_cmp(&b);
    let (equal, less) = (order == Some(Ordering::Equal), order == Some(Ordering::Less));
    match p % 8 {
        0 if p % 16 < 8 => equal,
        0 => equal || order.is_none(),
        1 if p % 16 < 8 => less,
        1 => less || order.is_none(),
        2 if p % 16 < 8 => less || equal,
        2 => less || equal || order.is_none(),
        3 => p % 16 < 8 && order.is_none(),
        4 if p % 16 < 8 => !equal,
        4 => !equal && order.is_some(),
        5 if p % 16 < 8 => !less,
        5 => !less && order.is_some(),
        6 if p % 16 < 8 => !(less || equal),
        6 => order == Some(Ordering::Greater),
        _ => p % 16 > 8 || order.is_some(),
    }
}

/// The lanes that predicate `P` holds for, one bit each: of eight `f32`
/// and of four `f64`.
#[target_feature(enable = "avx")]
fn masks<const P: i32>(a: [f32; 8], b: [f32; 8]) -> [i32; 2] {
    let [x, y] = [a, b].map(|v| unsafe { _mm256_loadu_ps(v.as_ptr()) });
    let singles = _mm256_movemask_ps(_mm256_cmp_ps::<P>(x, y));
    let [x, y] = [x, y].map(|v| _mm256_cvtps_pd(_mm256_castps256_ps128(v)));
    [singles, _mm256_movemask_pd(_mm256_cmp_pd::<P>(x, y))]
}

macro_rules! check {
    ($supported:expr, $($p:literal)*) => {{
        let mut right = 0;
        $(for turn in 0..8 {
            let a = VALUES;
            let b = std::array::from_fn(|i| VALUES[(i + turn) % 8]);
            let expected = [8, 4].map(|n| {
                (0..n).map(|i| (holds($p, a[i] as f64, b[i] as f64) as i32) << i).sum::<i32>()
            });
            right += (!$supported || unsafe { masks::<$p>(a, b) } == expected) as u32;
        })*
        right
    }};
}

fn main() {
    let supported = is_x86_feature_detected!("avx");
    let right = check!(supported, 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23
        24 25 26 27 28 29 30 31);
    println!("{right} of {} comparisons", 32 * 8);
}
