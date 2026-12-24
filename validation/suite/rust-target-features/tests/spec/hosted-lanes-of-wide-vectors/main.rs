//! `Simd` vectors of 16, 32 and 64 bytes: each operation against the same
//! operation on arrays of lanes.
#![feature(portable_simd)]

use std::hint::black_box;
use std::simd::prelude::*;
use std::simd::{Select, StdFloat, simd_swizzle};

/// Lanes that differ in their sign bits and in both halves.
macro_rules! inputs {
    ($t:ty, $n:literal) => {
        black_box([
            std::array::from_fn::<$t, $n, _>(|i| (i as i64 * 7001 - 9000) as $t),
            std::array::from_fn::<$t, $n, _>(|i| (4000 - i as i64 * 3001) as $t),
        ])
    };
}

macro_rules! check_integers {
    ($($t:ident $n:literal $last:literal),*) => {$({
        let [a, b] = inputs!($t, $n);
        let (x, y) = (Simd::from_array(a), Simd::from_array(b));
        let each = |f: fn($t, $t) -> $t| -> [$t; $n] { std::array::from_fn(|i| f(a[i], b[i])) };
        let count = black_box(<$t>::BITS as $t / 2 - 1);

        assert_eq!((x + y).to_array(), each(|a, b| a.wrapping_add(b)));
        assert_eq!((x * y).to_array(), each(|a, b| a.wrapping_mul(b)));
        assert_eq!(x.saturating_sub(y).to_array(), each(|a, b| a.saturating_sub(b)));
        assert_eq!(x.simd_max(y).to_array(), each(|a, b| a.max(b)));
        assert_eq!((x >> Simd::splat(count)).to_array(), a.map(|a| a >> count));
        assert_eq!((x << Simd::splat(count)).to_array(), a.map(|a| a << count));

        let less = x.simd_lt(y);
        assert_eq!(less.to_array(), std::array::from_fn(|i| a[i] < b[i]));
        assert_eq!(less.to_bitmask(), (0..$n).map(|i| ((a[i] < b[i]) as u64) << i).sum::<u64>());
        assert_eq!(less.select(x, y).to_array(), each(|a, b| if a < b { a } else { b }));

        // The other half, the other vector's lanes, and the whole reversed.
        assert_eq!(x.rotate_elements_left::<{ $n / 2 }>()[0], a[$n / 2]);
        assert_eq!(x.interleave(y).1[$n - 1], b[$n - 1]);
        assert_eq!(x.reverse()[1], a[$last - 1]);
    })*};
}

macro_rules! check_floats {
    ($($t:ident $n:literal),*) => {$({
        let [mut a, b] = inputs!($t, $n);
        a[1] = $t::NAN;
        let (x, y) = (Simd::from_array(a), Simd::from_array(b));
        assert_eq!((x / y).to_array().map($t::to_bits)[2..], a.iter().zip(&b).map(|(a, b)| (a / b).to_bits()).collect::<Vec<_>>()[2..]);
        assert_eq!(x.simd_ge(y).to_array(), std::array::from_fn(|i| a[i] >= b[i]));
        assert_eq!(x.simd_ne(x).to_array(), a.map(|a| a.is_nan()));
        assert_eq!((-y).abs().sqrt().to_array(), b.map(|b| b.abs().sqrt()));
        assert_eq!(x.cast::<i32>().to_array(), a.map(|a| a as i32));
        assert_eq!(y.mul_add(y, y).to_array(), b.map(|b| b.mul_add(b, b)));
    })*};
}

fn main() {
    check_integers!(i8 16 15, u8 32 31, i8 64 63, u16 8 7, i16 16 15, u16 32 31);
    check_integers!(u32 4 3, i32 8 7, u32 16 15, i64 2 1, u64 4 3, i64 8 7);
    check_floats!(f32 4, f32 8, f32 16, f64 2, f64 4, f64 8);

    let [a, b] = inputs!(i32, 8);
    let (x, y) = (Simd::from_array(a), Simd::from_array(b));
    let mixed = simd_swizzle!(x, y, [1, 0, 9, 8, 4, 12, 7, 15]);
    assert_eq!(mixed.to_array(), [a[1], a[0], b[1], b[0], a[4], b[4], a[7], b[7]]);
    println!("{mixed:?}");
}
