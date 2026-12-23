// Trait methods' opaque results, declared by a library and implemented on both sides.
//# lib rp
pub trait Tr { fn need(&self) -> impl Iterator<Item = u32>; }
pub trait Dv { fn given(&self) -> impl std::fmt::Display { 7u8 } }
pub struct A;
impl Tr for A { fn need(&self) -> impl Iterator<Item = u32> { 1..4 } }
impl Dv for A {}
//# bin main
use rp::{A, Dv, Tr};
struct B(u32);
impl Tr for B { fn need(&self) -> impl Iterator<Item = u32> { std::iter::repeat(self.0).take(2) } }
impl Dv for B { fn given(&self) -> impl std::fmt::Display { "own" } }
fn sum<T: Tr>(t: &T) -> u32 { t.need().sum() }
fn main() { println!("{} {} {} {}", sum(&A), sum(&B(5)), A.given(), B(1).given()); }
//# output
6 10 7 own
