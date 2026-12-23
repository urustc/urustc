//! `where Self: Sized` on a member sizes `Self` in its body too: a type
//! written there may hold `Self` where only a sized type may stand.
use std::mem::{size_of, size_of_val};

trait Record {
    type Key: ?Sized;

    fn weight(&self) -> usize;

    fn total(all: &[Self]) -> usize
    where
        Self: Sized,
    {
        let first: &[Self] = &all[..1];
        <[Self] as Sum>::sum(all) + <[Self]>::len(first)
    }

    fn bytes(all: &[Self]) -> usize
    where
        Self: Sized,
    {
        let measure = |part: &[Self]| -> usize { size_of_val::<[Self]>(part) };
        measure(all)
    }

    fn padded() -> usize
    where
        Self: Copy,
    {
        size_of::<(Self, u8)>() + size_of::<[Self; 3]>()
    }

    fn keys(all: &[Self::Key]) -> usize
    where
        Self::Key: Sized,
    {
        let same: &[Self::Key] = all;
        let none: Option<(Self::Key, u8)> = None;
        <[Self::Key]>::len(same) + usize::from(none.is_none())
    }
}

trait Sum {
    fn sum(&self) -> usize;
}

impl<T: Record> Sum for [T] {
    fn sum(&self) -> usize {
        self.iter().map(Record::weight).sum()
    }
}

impl Record for u16 {
    type Key = char;
    fn weight(&self) -> usize {
        usize::from(*self)
    }
}

impl Record for str {
    type Key = str;
    fn weight(&self) -> usize {
        self.len()
    }
}

struct Slot<T: ?Sized>(T);

impl<T: ?Sized> Slot<T> {
    fn size(&self) -> usize {
        size_of_val(self)
    }

    fn take(self) -> (T, usize)
    where
        T: Sized,
    {
        let pair: (Slot<T>, u8) = (self, 1);
        (pair.0.0, size_of::<(T, T)>())
    }
}

fn main() {
    let all = [1u16, 2, 3];
    println!("{} {} {}", u16::total(&all), u16::bytes(&all), u16::padded());
    println!("{} {}", <u16 as Record>::keys(&['a', 'b']), "text".weight());
    println!("{} {:?}", Slot([1u8; 5]).size(), Slot(7u32).take());
}
