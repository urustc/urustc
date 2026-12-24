//! Where the context expects a type, each branch is coerced to it as soon as
//! it has been checked. What that decides is known in the later branches,
//! and the branches need no type in common.

use std::fmt::Debug;

/// The first branch gives `lines` its type.
fn lines(empty: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if empty {
        lines
    } else {
        lines.push("line".into());
        println!("{}", lines[0].len());
        lines
    }
}

fn label(kind: u8) -> Option<String> {
    let last = None;
    match kind {
        0 => None,
        1 => last,
        _ => Some(format!("{}", last.map_or(7, |text| text.len()))),
    }
}

/// A literal is decided in the same way.
fn ones(all: bool) -> u8 {
    let bits = 200;
    #[cfg(ones_first)]
    let _count = bits.count_ones();
    if all { bits } else { bits.count_ones() as u8 }
}

/// `count` is a method of `Source<&T>` only for a sized `T`. The branch with
/// `target` decides that `T` is `str`, so the last one calls the trait's.
struct Source<T>(Option<T>);

impl<'a, T: ?Sized> Source<&'a T> {
    fn target(self) -> &'a T {
        self.0.unwrap()
    }
}

impl<T> Source<&T> {
    fn count(&self) -> usize {
        size_of::<T>()
    }
}

trait Count {
    fn count(&self) -> usize;
}

impl<T: ?Sized> Count for Source<&T> {
    fn count(&self) -> usize {
        usize::from(self.0.is_some())
    }
}

fn text(given: bool) -> &'static str {
    let source = Source(None);
    if given {
        source.target()
    } else {
        println!("{}", source.count());
        ""
    }
}

/// None of these branches coerces to the type of another one.
fn bytes<'a>(kind: u8, pair: &'a mut [u8; 2], list: &'a mut Vec<u8>) -> &'a [u8] {
    match kind {
        0 => pair,
        1 => &[7],
        2 => list,
        _ => &[],
    }
}

fn shown<'a>(first: bool, number: &'a mut u8, letter: &'a char) -> &'a dyn Debug {
    if first { number } else { letter }
}

trait Store {
    type Item: Debug;
}

impl Store for char {
    type Item = [u8; 2];
}

enum Entry<S: Store> {
    Held(S::Item),
    Boxed(Box<S::Item>),
    Named(&'static str),
}

/// The first branch has a reference to `S::Item`, which the object holds.
fn entry<S: Store>(entry: &Entry<S>) -> &dyn Debug {
    match entry {
        Entry::Held(item) => item,
        Entry::Boxed(item) => &**item,
        Entry::Named(name) => name,
    }
}

fn boxed(entry: Entry<char>) -> Box<dyn Debug> {
    match entry {
        Entry::Boxed(item) => item,
        Entry::Held(item) => Box::new(item),
        Entry::Named(name) => Box::new(name),
    }
}

/// The two references have no common type without the expected one.
#[cfg(no_expectation)]
fn unrelated(first: bool, pair: &mut [u8; 2]) -> usize {
    let bytes = if first { pair } else { &[7] };
    bytes.len()
}

fn main() {
    println!("{:?} {:?}", lines(true), lines(false));
    println!("{:?} {:?} {:?}", label(0), label(1), label(2));
    println!("{} {}", ones(true), ones(false));
    println!("{:?}", text(false));
    for kind in 0..4 {
        println!("{:?}", bytes(kind, &mut [1, 2], &mut vec![3, 4, 5]));
    }
    let [held, kept]: [Entry<char>; 2] = [Entry::Held([1, 2]), Entry::Boxed(Box::new([3, 4]))];
    println!("{:?} {:?} {:?}", entry(&held), entry(&kept), entry::<char>(&Entry::Named("five")));
    println!("{:?} {:?}", boxed(kept), boxed(held));
    println!("{:?} {:?}", shown(true, &mut 5, &'x'), shown(false, &mut 5, &'x'));
}
