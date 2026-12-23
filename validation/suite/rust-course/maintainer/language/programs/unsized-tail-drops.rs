// Destructors of structs with unsized tails take their pointer's metadata.
//# bin main
use std::mem::{size_of_val, ManuallyDrop}; use std::cell::Cell;
struct Rec<'a, T: ?Sized> { n: &'a Cell<usize>, field: T }
impl<T: ?Sized> Drop for Rec<'_, T> { fn drop(&mut self) { println!("drop {}", size_of_val(&self.field)); self.n.set(size_of_val(&self.field)); } }
struct D(u8); impl Drop for D { fn drop(&mut self) { println!("d{}", self.0); } }
trait E {} impl E for D {} impl E for u32 {}
fn main() { let n = Cell::new(0);
 let mut o = ManuallyDrop::new(Rec { n: &n, field: [1u16, 2, 3] }); let w: &mut Rec<'_, [u16]> = &mut *o; println!("{}", size_of_val(&w.field)); unsafe { std::ptr::drop_in_place(w) }; println!("{}", n.get());
 let mut o = ManuallyDrop::new(Rec { n: &n, field: [D(1), D(2)] }); let w: &mut Rec<'_, [D]> = &mut *o; unsafe { std::ptr::drop_in_place(w) }; println!("{}", n.get());
 let mut o = ManuallyDrop::new(Rec { n: &n, field: D(3) }); let w: &mut Rec<'_, dyn E + '_> = &mut *o; unsafe { std::ptr::drop_in_place(w) }; println!("{}", n.get());
 let b: Box<Rec<'_, [D]>> = Box::new(Rec { n: &n, field: [D(4), D(5)] }); drop(b); println!("{}", n.get());
 let b: Box<Rec<'_, dyn E>> = Box::new(Rec { n: &n, field: 7u32 }); drop(b); println!("{}", n.get());
}
//# output
6
drop 6
6
drop 2
d1
d2
2
drop 1
d3
1
drop 2
d4
d5
2
drop 4
4
