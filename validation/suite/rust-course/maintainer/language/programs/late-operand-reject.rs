// The result of an operator whose operands a later call gives
//# bin main
use std::ops::Mul;
fn scale<T: Mul>(value: T, by: T) -> T {
    (|v, k| v * k)(value, by)
}
fn main() {
    let _ = scale(2, 3);
}
//# error incompatible types
