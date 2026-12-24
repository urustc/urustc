//! The output of a parenthesized callable trait cannot be `impl Trait`, even
//! in the result of a function.

use std::fmt::Debug;

fn make(step: u8) -> Box<dyn Fn(u8) -> impl Debug> {
    Box::new(move |value| value + step)
}

fn main() {
    println!("{:?}", make(1)(2));
}
