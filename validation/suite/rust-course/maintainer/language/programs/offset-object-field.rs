//# bin main
#![feature(offset_of_slice)]
#[repr(C)]
struct Tail<T: ?Sized> {
    tag: u8,
    last: T,
}
fn main() {
    println!("{}", std::mem::offset_of!(Tail<dyn Send>, last));
}
//# error offset field requires a statically known alignment
