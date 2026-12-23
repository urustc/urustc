// An array offers its first element's niche, in types and in constants.
//# bin main
use std::mem::size_of as s; use std::num::NonZeroU8 as N;
#[allow(dead_code)] enum T { B(u8), W(u16) }
#[allow(dead_code)] struct A([bool; 2], u8); #[allow(dead_code)] struct Z([bool; 0], u8);
#[allow(dead_code)] struct L { a: bool, b: [T; 3] } #[allow(dead_code)] struct M { a: u32, b: [bool; 4], c: T }
#[allow(dead_code)] enum Three { X([bool; 3]), Y, Q }
fn main() { println!("{} {} {} {} {} {} {} {} {} {}", s::<Option<[bool; 2]>>(), s::<Option<[bool; 0]>>(), s::<Option<A>>(), s::<Option<Z>>(), s::<Option<L>>(), s::<Option<M>>(), s::<Option<Option<M>>>(), s::<Three>(), s::<Option<[N; 4]>>(), s::<Option<[Option<N>; 4]>>());
 let v: Option<Option<[bool; 2]>> = Some(None); let w: Option<[N; 2]> = std::hint::black_box(None); println!("{:?} {:?} {:?}", v, w, std::hint::black_box(Some([true, false]))); }
//# output
2 1 3 2 14 12 12 3 4 5
Some(None) None Some([true, false])
