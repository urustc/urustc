//! This crate has no `impl Trait` of its own. The instances it makes of the
//! library's generic functions still call functions that return one: they need
//! the hidden type's representation, whether the function's code is made here
//! or was compiled with the library.

fn main() {
    println!("{}", series::sum([1u8, 2, 3].iter().copied()));
    println!("{}", series::sum([70_000u32, 5].into_iter()));
    println!("{}", series::sum_of_bytes(vec![4, 5]));

    let mut text = String::new();
    let count = series::visit(3, |at, n| text += &format!("{at}:{n} "));
    println!("{count} {text}{}", series::visit_none());
}
