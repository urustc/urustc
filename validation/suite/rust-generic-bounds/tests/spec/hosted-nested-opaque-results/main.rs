//! A bound of an opaque result can name an associated type that is opaque too.
//! The body gives both hidden types, and the caller knows only their bounds.
use std::fmt::{Debug, Display};

fn evens(limit: u32) -> impl Iterator<Item = impl Debug + Clone> {
    (0..limit).filter(|n| n % 2 == 0)
}

/// Items and iterator both borrow the words.
fn numbered(words: &[String]) -> impl Iterator<Item = (usize, impl AsRef<str>)> {
    words.iter().enumerate()
}

fn rows(table: &[Vec<u8>]) -> impl Iterator<Item = impl Iterator<Item = impl Debug>> {
    table.iter().map(|row| row.iter())
}

fn adders(steps: &[u8]) -> impl Iterator<Item = impl Fn(u8) -> u8> {
    steps.iter().map(|step| move |n| n + step)
}

/// The items do not borrow the input, so they can outlive it.
fn lengths(words: &[String]) -> impl Iterator<Item = impl Display + use<>> {
    words.iter().map(|word| word.len())
}

/// Each implementation gives the type of its parts.
trait Parts {
    fn parts(&self) -> impl Iterator<Item = impl Display>;
}

struct Path(&'static str);

impl Parts for Path {
    fn parts(&self) -> impl Iterator<Item = impl Display> {
        self.0.split('/')
    }
}

struct Digits(u32);

impl Parts for Digits {
    fn parts(&self) -> impl Iterator<Item = impl Display> {
        let n = self.0;
        (0..3).rev().map(move |place| n / 10u32.pow(place) % 10)
    }
}

fn joined(source: &impl Parts) -> String {
    let parts: Vec<String> = source.parts().map(|part| part.to_string()).collect();
    parts.join("-")
}

fn main() {
    let found: Vec<_> = evens(5).collect();
    println!("{:?} {:?}", found.clone(), found);

    let words = ["one".to_string(), "three".to_string()];
    for (at, word) in numbered(&words) {
        println!("{at} {}", word.as_ref());
    }
    for row in rows(&[vec![1, 2], vec![3]]) {
        println!("{:?}", row.collect::<Vec<_>>());
    }
    println!("{:?}", adders(&[1, 10]).map(|add| add(5)).collect::<Vec<_>>());

    let first = {
        let words = vec!["four".to_string()];
        lengths(&words).next()
    };
    println!("{}", first.unwrap());
    println!("{} {}", joined(&Path("usr/lib")), joined(&Digits(407)));
}
