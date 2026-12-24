//! Results made of another library's.
use std::fmt::Debug;

pub fn pair(name: &str) -> impl Debug + use<> {
    (shapes::named(name), 1)
}

pub fn sums(list: &[u32]) -> impl Iterator<Item = u32> {
    shapes::larger(list, &1).copied().map(shapes::adder(10))
}

pub async fn lengths(texts: &[&str]) -> usize {
    let mut total = 0;
    for text in texts {
        total += shapes::length(text).await;
    }
    total
}
