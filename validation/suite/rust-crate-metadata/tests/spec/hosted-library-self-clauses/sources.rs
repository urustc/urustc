//! Traits whose supertraits stand in a `where Self:` clause.
use std::convert::Infallible;

pub trait Source {
    type Error;
    fn read(&mut self) -> Result<u8, Self::Error>;
}

/// A source that never fails.
pub trait Steady
where
    Self: Source<Error = Infallible>,
{
    fn next(&mut self) -> u8 {
        let Ok(byte) = self.read();
        byte
    }
}

pub trait Bytes
where
    Self: Iterator<Item = u8>,
{
    fn total(&mut self) -> u32 {
        self.map(u32::from).sum()
    }
}

impl<I: Iterator<Item = u8>> Bytes for I {}
