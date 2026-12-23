//! Generic functions and types that two crates instantiate alike.
use std::fmt::Debug;
use std::panic::Location;

pub struct Shelf<T: Debug> {
    pub name: &'static str,
    items: Vec<T>,
}

impl<T: Debug> Shelf<T> {
    pub const fn new(name: &'static str) -> Self {
        Shelf { name, items: Vec::new() }
    }

    pub fn put(&mut self, item: T) -> &mut Self {
        self.items.push(item);
        self
    }

    /// Reports its caller's line where there is no item `at`.
    #[track_caller]
    pub fn at(&self, at: usize) -> Result<&T, u32> {
        self.items.get(at).ok_or(Location::caller().line())
    }
}

impl<T: Debug> Drop for Shelf<T> {
    fn drop(&mut self) {
        println!("empty {} {:?}", self.name, self.items);
    }
}

/// A function the compiler runs and the program too.
pub const fn widest<const N: usize>(widths: [u32; N]) -> u32 {
    let (mut at, mut widest) = (0, 0);
    while at < N {
        if widths[at] > widest {
            widest = widths[at];
        }
        at += 1;
    }
    widest
}

pub trait Label {
    fn label(&self) -> String;
}

impl<T: Debug> Label for Shelf<T> {
    fn label(&self) -> String {
        format!("{}:{}", self.name, self.items.len())
    }
}

/// Adds with the overflow check of the crate that compiles it.
pub fn total<T: Copy + Into<u8>>(items: &[T]) -> u8 {
    items.iter().fold(0, |sum, &item| sum + item.into())
}

pub fn labels<T: Debug + 'static>(shelf: Shelf<T>) -> Box<dyn Label> {
    Box::new(shelf)
}
