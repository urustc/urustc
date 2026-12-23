// Array lengths that call a method of an array, in a crate that implements
// std's traits: the method lookup asks those implementations while the
// crate's own declarations are still being read.

use std::ops::{Add, Deref};

struct Stack<T>(Vec<T>);
impl<T> Deref for Stack<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

struct Down(u8);
impl Iterator for Down {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

struct Bag;
impl IntoIterator for Bag {
    type Item = u8;
    type IntoIter = Down;
    fn into_iter(self) -> Down {
        Down(3)
    }
}

#[derive(Clone, Copy, Debug)]
struct Units(usize);
impl Add for Units {
    type Output = Units;
    fn add(self, other: Units) -> Units {
        Units(self.0 + other.0)
    }
}

macro_rules! kinds {
    ($($name:ident),*) => {
        #[derive(Clone, Copy, Debug)]
        enum Kind { $($name),* }
        impl Kind {
            const ALL: [Kind; [$(Kind::$name),*].len()] = [$(Kind::$name),*];
            const NAMES: [&'static str; [$(stringify!($name)),*].len()] =
                [$(stringify!($name)),*];
        }
    };
}
kinds!(Copper, Iron, Tin);

const SUM: [u8; [[1, 2], [3, 4]][1].len() + "ab".len()] = [1; 4];
type Pairs = [u16; Kind::ALL.len() * 2];
struct Header {
    bytes: [u8; [0; 3].len()],
}

fn main() {
    println!("{:?} {:?}", Kind::ALL, Kind::NAMES);
    let pairs: Pairs = [1; 6];
    let header = Header { bytes: [2; 3] };
    println!("{SUM:?} {} {}", pairs.len(), header.bytes.len());
    println!("{} {:?}", Stack(vec![1, 2]).len(), Units(1) + Units(2));
    println!("{:?}", Bag.into_iter().collect::<Vec<_>>());
}
