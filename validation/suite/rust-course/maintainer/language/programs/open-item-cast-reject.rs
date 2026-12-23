// A function cast to an inferred type nothing gives is ambiguous, not an invalid cast.
//# bin main
fn half(x: u8) -> u8 {
    x / 2
}
fn call<F: Fn(u8) -> u8>(f: F) -> u8 {
    f(8)
}
fn main() {
    println!("{}", call(half as _));
}
//# error trait obligation requires an unambiguous matching assumption or implementation
