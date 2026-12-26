//! Square roots, which every processor computes and rounds correctly itself.

use std::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
fn single(number: f32) -> f32 {
    number.sqrt()
}

#[unsafe(no_mangle)]
#[inline(never)]
fn double(number: f64) -> f64 {
    number.sqrt()
}

/// Two in one loop, one of a sum.
#[inline(never)]
fn normalize(points: &mut [[f32; 3]]) {
    for point in points {
        let length = (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
        for part in point {
            *part = (*part / length).abs().sqrt();
        }
    }
}

#[inline(never)]
fn all(numbers: &mut [f64; 9]) {
    for number in numbers {
        *number = number.sqrt();
    }
}

fn main() {
    for number in [2.0, 0.25, 1e-45, 3e38, f32::INFINITY, 0.0, -0.0] {
        print!("{:08x} ", single(black_box(number)).to_bits());
    }
    println!();
    for number in [2.0, 1e300, 5e-324, 1e16, f64::INFINITY, 0.0, -0.0] {
        print!("{:016x} ", double(black_box(number)).to_bits());
    }
    println!();
    println!("{} {}", single(-1.0).is_nan(), double(f64::NAN).is_nan());
    println!(
        "{} {}",
        single(-1e-45).is_nan(),
        double(-f64::INFINITY).is_nan()
    );

    let mut points = [[3.0, 4.0, 12.0], [1.0, -2.0, 2.0], [0.0, 0.0, 0.5]];
    normalize(black_box(&mut points));
    println!("{points:?}");
    let mut numbers = std::array::from_fn(|at| at as f64);
    all(black_box(&mut numbers));
    println!("{numbers:?}");
}
