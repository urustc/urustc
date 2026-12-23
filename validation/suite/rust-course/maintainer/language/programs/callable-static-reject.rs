// A function item of a static input needs its argument to be static.
//# bin main
fn keep(s: &'static u8) -> u8 { *s }
fn total(x: &[u8]) -> u8 { x.iter().map(keep).sum() }
fn main() { println!("{}", total(&[1, 2])); }
//# error required lifetime does not outlive its target
