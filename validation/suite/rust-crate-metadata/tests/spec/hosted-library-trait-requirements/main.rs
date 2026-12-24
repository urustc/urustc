// Impls that meet everything the library's traits require, some only under
// their own bounds.
use contracts::{Bytes, Named, Report, Shape, Source, describe};
use std::fmt::Debug;

struct Pair<T>(T, T);

// The order of the impls does not matter.
impl<T: Named> Shape for Pair<T> {
    fn sides(&self) -> u32 {
        8
    }
}

impl<T: Named> Named for Pair<T> {
    fn name(&self) -> String {
        format!("{} and {}", self.0.name(), self.1.name())
    }
}

impl Named for Square {
    fn name(&self) -> String {
        "square".to_string()
    }
}

struct Square;

struct Lowercase<I>(I);

impl<I: Iterator<Item = u8>> Iterator for Lowercase<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<u8> {
        Some(self.0.next()?.to_ascii_lowercase())
    }
}

impl<I> Bytes for Lowercase<I> where I: Iterator<Item = u8> {}

struct Console;

impl<T: Debug + Clone> Report<Vec<T>> for Console {}

impl Source for Square {
    type Output = [u8; 2];

    fn get(&self) -> [u8; 2] {
        [4, 1]
    }
}

// `T: Source` implies `T::Output: Debug`.
fn show<T: Source>(source: &T) -> String {
    format!("{:?}", source.get())
}

fn main() {
    println!("{}", describe(&Pair(Square, Square)));
    println!("{}", Lowercase("AB".bytes()).total());
    println!("{}", Console.report(vec![1, 2]));
    println!("{}", show(&Square));
}
