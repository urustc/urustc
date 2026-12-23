// A panic in a library's `const fn` is the client's error.
//# lib l
pub const fn positive(x: i32) -> i32 { assert!(x > 0, "not positive"); x }
//# bin main
const BAD: i32 = l::positive(-1);
fn main() { println!("{BAD}"); }
//# error constant evaluation panicked
