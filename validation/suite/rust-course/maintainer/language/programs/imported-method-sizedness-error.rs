//# lib l
pub trait Sink { fn put<T: ?Sized>(&self, value: &T) -> usize; }
//# bin u
struct S;
impl l::Sink for S { fn put<T>(&self, _: &T) -> usize { size_of::<T>() } }
fn main() { l::Sink::put(&S, &1); }
//# error implementation method imposes a stronger generic requirement
