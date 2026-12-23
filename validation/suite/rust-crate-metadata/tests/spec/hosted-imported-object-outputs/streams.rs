//! Traits whose supertraits say what an associated type is.

pub trait Numbers: Iterator<Item = u32> {}
impl<I: Iterator<Item = u32>> Numbers for I {}

/// The equality is about `Iterator`, a supertrait of the one named here.
pub trait Ends: DoubleEndedIterator<Item = u32> {}
impl<I: DoubleEndedIterator<Item = u32>> Ends for I {}

pub trait Read<K> {
    type Value;
    fn read(&self, key: K) -> Self::Value;
}

/// Each application of the same trait has its own value.
pub trait Store: Read<u8, Value = u16> + Read<u16, Value = u32> {
    fn sum(&self) -> u32 {
        u32::from(self.read(1u8)) + self.read(2u16)
    }
}

pub struct Offset(pub u16);

impl Read<u8> for Offset {
    type Value = u16;
    fn read(&self, key: u8) -> u16 {
        self.0 + u16::from(key)
    }
}

impl Read<u16> for Offset {
    type Value = u32;
    fn read(&self, key: u16) -> u32 {
        u32::from(self.0) * 1000 + u32::from(key)
    }
}

impl Store for Offset {}

/// The lifetime in the equality is the trait's.
pub trait Views<'a, T: 'a>: Iterator<Item = &'a T> {}
impl<'a, T: 'a, I: Iterator<Item = &'a T>> Views<'a, T> for I {}

/// A parenthesized bound names its output the same way.
pub trait Rule: Fn(&u32) -> bool {}
impl<F: Fn(&u32) -> bool> Rule for F {}
