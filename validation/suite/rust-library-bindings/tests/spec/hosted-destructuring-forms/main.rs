//! Destructuring assignments store each part into the place written for
//! it, in every form of assignee.
use std::cell::Cell;

struct Pair(u32, u64, u32);

struct Record {
    tag: u8,
    first: u32,
    wide: u64,
    last: u32,
}

struct Generic<'a, T> {
    shared: &'a T,
    list: Vec<T>,
    count: usize,
}

enum One {
    Only { a: u8, b: u8 },
}

union Bits {
    float: f32,
    word: u32,
}

mod nested {
    pub struct Outer {
        pub x: u8,
        pub y: super::Pair,
    }
}

impl Record {
    // The record's layout orders its fields unlike the pair's.
    fn set(&mut self, pair: Pair) {
        Pair(self.last, self.wide, self.first) = pair;
    }

    fn swap(&mut self, other: Record) {
        Record { first: self.last, last: self.first, tag: self.tag, wide: _ } = other;
    }

    fn some(&mut self, other: Record) {
        Self { first: self.last, .. } = other;
    }

    fn values(&self) -> (u8, u32, u64, u32) {
        (self.tag, self.first, self.wide, self.last)
    }
}

struct Noted<'a>(&'a Cell<u32>, u32);

impl Drop for Noted<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() * 10 + self.1);
    }
}

struct Two<'a> {
    x: Noted<'a>,
    y: Noted<'a>,
}

fn records() {
    let mut record = Record { tag: 9, first: 0, wide: 0, last: 0 };
    record.set(Pair(1, 2, 3));
    println!("{:?}", record.values());
    record.swap(Record { tag: 7, first: 10, wide: 20, last: 30 });
    println!("{:?}", record.values());
    record.some(Record { tag: 1, first: 11, wide: 1, last: 1 });
    println!("{:?}", record.values());
    let (mut x, mut y);
    nested::Outer { x, y: Pair(.., y) } = nested::Outer { x: 5, y: Pair(1, 2, 6) };
    println!("{x} {y}");
    One::Only { b: x, a: _ } = One::Only { a: 1, b: 2 };
    Pair(y, ..) = Pair(77, 1, 2);
    println!("{x} {y}");
    let word: u32;
    unsafe { Bits { word } = Bits { float: 1.0 } };
    println!("{word:#x}");
}

fn sequences() {
    let (mut a, mut b, mut c): (u8, u8, u8);
    (a, .., b) = (1, 2u64, "x", 4);
    println!("{a} {b}");
    (.., a, b) = (1, 2u64, 5, 6);
    println!("{a} {b}");
    (..) = (1, 2);
    (a, ..) = (8,);
    [b, .., c] = [1, 2, 3, 4, 5];
    println!("{a} {b} {c}");
    [.., b, c] = [1, 2, 3, 4, 5];
    println!("{b} {c}");
    ((a, ..), [.., (b, _)], c) = ((3, "y", 'c'), [(1, 'a'), (2, 'b')], 9);
    println!("{a} {b} {c}");
}

fn generic() {
    let (small, large) = (5u16, 6u16);
    let (mut shared, mut list) = (&large, vec![]);
    println!("{shared} {}", list.len());
    let mut counts = [0; 3];
    Generic { shared, list, count: counts[1] } = Generic { shared: &small, list: vec![1u16, 2], count: 4 };
    println!("{shared} {} {counts:?}", list.len());
}

fn captured() {
    let log = Cell::new(0);
    {
        let mut place = Noted(&log, 1);
        let two = Two { x: Noted(&log, 2), y: Noted(&log, 3) };
        Two { x: place, .. } = two;
        println!("{}", log.get());
        let mut replace = || Two { y: place, .. } = Two { x: Noted(&log, 4), y: Noted(&log, 5) };
        replace();
        println!("{}", log.get());
    }
    println!("{}", log.get());
}

fn main() {
    records();
    sequences();
    generic();
    captured();
}
