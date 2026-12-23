//! A library's method is one function: it has the same address in
//! every crate that names it.

use shelf::Shelf;

fn main() {
    let empty: fn() -> Shelf = Shelf::empty;
    let mut shelf = (clerk::OPENER)();
    println!("{} {}", shelf.add(4), shelf.add(2));
    println!("{}", std::ptr::fn_addr_eq(empty, clerk::OPENER));
}
