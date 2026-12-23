// Branches of one struct meet at the expected or the unsized application.
//# bin main
trait Read { fn value(&self) -> u8; }
struct N(u8);
impl Read for N { fn value(&self) -> u8 { self.0 } }
struct M(u16);
impl Read for M { fn value(&self) -> u8 { self.0 as u8 } }
fn first(b: bool, v: Box<dyn Read>) -> u8 { let r = if b { Box::new(N(8)) } else { v }; r.value() }
fn later(b: bool, v: Box<dyn Read>) -> u8 { let r = match b { true => v, false => Box::new(M(9)) }; r.value() }
fn slices(n: u8) -> Box<[u8]> {
    match n { 0 => Box::new([]), 1 => { let r = Box::new([1]); r } _ => { let r = Box::new([1, 2]); r } }
}
fn empty(v: Option<Box<dyn Iterator<Item = u32>>>) -> Box<dyn Iterator<Item = u32>> {
    if let Some(i) = v { Box::new(i.skip(1)) } else { let i = None.into_iter(); Box::new(i) }
}
fn main() {
    println!("{} {}", first(true, Box::new(M(1))), first(false, Box::new(M(2))));
    println!("{} {}", later(true, Box::new(N(3))), later(false, Box::new(N(4))));
    println!("{:?} {:?} {:?}", slices(0), slices(1), slices(2));
    println!("{:?} {:?}", empty(Some(Box::new(1..4))).collect::<Vec<_>>(), empty(None).next());
}
//# output
8 2
3 9
[] [1] [1, 2]
[2, 3] None
