//! Functions whose results only their bounds describe.
use std::fmt::Debug;

/// Private: clients can print and clone it, but not name it.
#[derive(Clone, Debug)]
struct Named {
    name: String,
}

impl Drop for Named {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

pub fn named(name: &str) -> impl Debug + Clone + use<> {
    Named { name: name.to_uppercase() }
}

pub fn text() -> impl AsRef<str> {
    String::from("text")
}

/// The result keeps the loan of `list` only.
pub fn larger<'a>(list: &'a [u32], limit: &u32) -> impl Iterator<Item = &'a u32> + use<'a> {
    let limit = *limit;
    list.iter().filter(move |item| **item > limit)
}

pub fn adder(amount: u32) -> impl Fn(u32) -> u32 + Copy {
    move |number| number + amount
}

pub async fn length(text: &str) -> usize {
    text.len()
}
