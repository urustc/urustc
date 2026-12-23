// A box does not unsize to an object its value does not implement.
//# bin main
trait Read { fn value(&self) -> u8; }
fn pick(b: bool, v: Box<dyn Read>) -> u8 { let r = if b { Box::new(8u8) } else { v }; r.value() }
fn main() {}
//# error incompatible types
