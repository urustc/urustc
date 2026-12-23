// A box does not unsize to an object its value does not implement.
//# bin main
use std::fmt::Debug;
fn send(v: Box<dyn Debug>) -> Box<dyn Debug + Send> { v }
fn main() {}
//# error incompatible types
