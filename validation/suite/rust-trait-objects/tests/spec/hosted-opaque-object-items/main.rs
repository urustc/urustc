//! An opaque type that a trait object's associated type equals: the
//! function's own in a result, the caller's in a parameter.

use std::fmt::Debug;

fn numbered<'a>(words: &'a [&str]) -> Box<dyn Iterator<Item = (usize, impl Debug + 'a)> + 'a> {
    Box::new(words.iter().map(|word| word.len()).enumerate())
}

fn groups() -> impl Iterator<Item = Box<dyn Iterator<Item = impl Debug>>> {
    let group = |size: u32| -> Box<dyn Iterator<Item = u32>> { Box::new(0..size) };
    (1..4).map(group)
}

fn show(items: Box<dyn Iterator<Item = impl Debug> + '_>) {
    let items: Vec<_> = items.map(|item| format!("{item:?}")).collect();
    println!("{}", items.join(" "));
}

trait Shelf {
    fn items<'a>(&'a self) -> Box<dyn Iterator<Item = impl Debug + 'a> + 'a>;
}

impl Shelf for Vec<String> {
    fn items<'a>(&'a self) -> Box<dyn Iterator<Item = impl Debug + 'a> + 'a> {
        Box::new(self.iter())
    }
}

impl Shelf for u8 {
    fn items<'a>(&'a self) -> Box<dyn Iterator<Item = impl Debug + 'a> + 'a> {
        Box::new((0..*self).rev())
    }
}

fn main() {
    show(numbered(&["one", "three"]));
    for group in groups() {
        show(group);
    }
    show(vec![String::from("cup")].items());
    show(3.items());
}
