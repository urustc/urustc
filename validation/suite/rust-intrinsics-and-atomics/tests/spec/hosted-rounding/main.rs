//! Every direction of rounding, for values at runtime and in a constant.
use std::hint::black_box;

macro_rules! directions {
    ($x:expr) => {{
        let x = $x;
        [x.floor(), x.ceil(), x.trunc(), x.round(), x.round_ties_even()]
    }};
}

const WIDE: [[f64; 5]; 3] = [directions!(2.5f64), directions!(-3.5f64), directions!(-0.5f64)];
const SINGLE: [[f32; 5]; 2] = [directions!(4.5f32), directions!(-0.25f32)];

fn main() {
    // The largest value with a fraction, and one that is integral already.
    let edge = 4503599627370495.5f64;
    for x in [2.5, -3.5, -0.5, 0.49999999999999994, edge, -1e300, f64::INFINITY] {
        println!("{x:?}: {:?}", directions!(black_box(x)));
    }
    for x in [2.5f32, -3.5, -0.25, 8388607.5, -3e30, f32::NEG_INFINITY] {
        println!("{x:?}: {:?}", directions!(black_box(x)));
    }
    let nan = directions!(black_box(f64::NAN));
    println!("{}", nan.iter().all(|x| x.is_nan()));
    println!("{WIDE:?}");
    println!("{SINGLE:?}");

    let halves: Vec<f64> = (-4..=4).map(|n| f64::from(n) / 2.0).collect();
    let mut sums = [0.0; 5];
    for &half in black_box(&halves) {
        for (sum, rounded) in sums.iter_mut().zip(directions!(half)) {
            *sum = *sum * 3.0 + rounded;
        }
    }
    println!("{sums:?}");
}
