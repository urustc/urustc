use std::hint::black_box;

// Every operand and result here is exact, so that no regrouping of the
// operations changes a result.
const TOTAL: f64 = 1.5_f64.algebraic_add(2.25).algebraic_mul(4.0);
const REST: f32 = 7.5_f32.algebraic_rem(2.0);

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b)
        .fold(0.0, |sum, (x, y)| sum.algebraic_add(x.algebraic_mul(*y)))
}

fn mean(values: &[f64]) -> f64 {
    let sum = values.iter().fold(0.0_f64, |sum, v| sum.algebraic_add(*v));
    sum.algebraic_div(values.len() as f64)
}

fn main() {
    println!("{TOTAL} {REST}");
    println!("{}", dot(&[1.5, -2.0, 0.25], &[4.0, 0.5, 8.0]));
    println!("{}", mean(&[1.0, 2.5, 4.0, -1.5]));
    let x = black_box(-7.5_f64);
    println!("{} {}", x.algebraic_rem(2.0), x.algebraic_sub(0.5));
}
