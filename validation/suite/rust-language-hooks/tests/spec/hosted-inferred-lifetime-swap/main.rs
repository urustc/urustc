// `old` takes its element type from a literal that names no lifetime. It has
// the type of the field up to that lifetime, so both borrows are passed as
// they are, without a dereference.

use std::mem;
use std::ops::{Deref, DerefMut};

#[derive(Clone, Copy, Debug)]
struct Entry<'a> {
    name: Option<&'a str>,
    key: u64,
}

struct Counted<T> {
    value: T,
    borrows: u32,
}

impl<T> Deref for Counted<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Counted<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.borrows += 1;
        &mut self.value
    }
}

struct Table<'a> {
    entries: Vec<Entry<'a>>,
    last: Counted<Entry<'a>>,
}

fn fill<T: Clone>(list: &mut Vec<T>, count: usize, value: T) {
    list.resize(count, value);
}

fn counted<T>(value: T) -> Counted<T> {
    Counted { value, borrows: 0 }
}

impl<'a> Table<'a> {
    fn grow(&mut self) {
        let mut old = Vec::new();
        fill(&mut old, self.entries.len() * 2, Entry { name: None, key: 0 });
        mem::swap(&mut old, &mut self.entries);
        for (at, &entry) in old.iter().enumerate() {
            self.entries[at * 2] = entry;
        }
    }

    fn replace_last(&mut self) -> Counted<Entry<'a>> {
        let mut last = counted(Entry { name: None, key: 9 });
        mem::swap(&mut last, &mut self.last);
        last
    }
}

fn main() {
    let name = String::from("first");
    let entry = Entry { name: Some(&name), key: 7 };
    let mut table = Table { entries: vec![entry; 2], last: counted(entry) };
    table.grow();
    println!("{:?}", table.entries);
    let last = table.replace_last();
    println!("{:?} {}", *last, last.borrows);
    println!("{:?} {}", *table.last, table.last.borrows);
    // Here the target is the value, which takes one dereference.
    let value: &mut Entry<'_> = &mut table.last;
    value.key += 1;
    println!("{:?} {}", table.last.value, table.last.borrows);
}
