// Inline constants of a library's functions are evaluated for the client's instances.
//# lib l
pub fn sized<const N: usize>() -> usize { const { assert!(N < 8, "too big"); } const { N * 2 } }
#[inline] pub fn plain() -> u32 { const { 3 + 4 } }
pub fn nested<T>() -> usize { const { (const { size_of::<T>() }) + 1 } }
pub fn lazy<const N: usize>(run: bool) -> usize { if run { const { assert!(N > 0); N } } else { 0 } }
pub const fn early<const N: usize>() -> usize { const { N + 1 } }
pub fn text<const B: bool>() -> &'static str { const { if B { "yes" } else { "no" } } }
pub trait K { const V: u8; }
pub fn assoc<T: K>() -> u8 { (|| const { T::V + 1 })() }
//# bin main
struct S; impl l::K for S { const V: u8 = 9; }
const E: usize = l::early::<4>();
fn main() { println!("{} {} {} {} {} {} {} {} {}", l::sized::<3>(), l::plain(), l::nested::<u32>(), l::lazy::<2>(true), E, l::text::<true>(), l::text::<false>(), l::assoc::<S>(), [0u8; l::early::<2>()].len()); }
//# output
6 7 5 2 5 yes no 10 3
