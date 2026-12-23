// Constants of enums over an array's niche.
//# bin main
use std::mem::size_of as s;
#[allow(dead_code)] struct L { a: bool, b: [Option<u8>; 3] }
const A: [u8; s::<Option<[bool; 2]>>()] = [0; 2]; const B: [u8; s::<Option<L>>()] = [0; 7];
const V: Option<[bool; 2]> = None; const W: Option<Option<[bool; 2]>> = Some(Some([true, false]));
const X: [Option<[bool; 1]>; 2] = [None, Some([true])];
fn main() { println!("{} {} {:?} {:?} {:?}", A.len(), B.len(), V, W, X);
  let mut a: Option<[&str; 2]> = std::hint::black_box(Some(["a", "b"])); if let Some(x) = &mut a { x[0] = "c"; } println!("{a:?}"); a = None; println!("{:?}", a); }
//# output
2 7 None Some(Some([true, false])) [None, Some([true])]
Some(["c", "b"])
None
