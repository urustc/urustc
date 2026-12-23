//# bin main
#![feature(offset_of_slice)]
#[repr(C)]
struct Tail<T: ?Sized> {
    tag: u8,
    last: T,
}
fn main() {
    println!("{}", std::mem::offset_of!(Tail<[u32]>, last));
    println!("{}", std::mem::offset_of!(Tail<Tail<[u16]>>, last));
    println!("{}", std::mem::offset_of!(Tail<dyn Send>, tag));
}
//# output
4
2
0
