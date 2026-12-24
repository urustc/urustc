//! A closure has Rust's calling convention, so that no cast gives a C function pointer for it.

fn main() {
    let length = (|text| text.len()) as extern "C" fn(&[u8]) -> usize;
    println!("{}", length(b"abc"));
}
