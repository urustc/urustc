// An unreached inline constant of a demanded instance is still evaluated.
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
fn main() { println!("{}", l::lazy::<0>(std::env::args().count() > 5)); }
//# error constant evaluation panicked
