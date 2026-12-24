use std::fmt::Debug;

pub trait Named {
    fn name(&self) -> String;
}

/// Requires a supertrait of the implementing type.
pub trait Shape: Named {
    fn sides(&self) -> u32;
}

/// Requires an iterator with a fixed item.
pub trait Bytes: Iterator<Item = u8> {
    fn total(self) -> u32
    where
        Self: Sized,
    {
        self.map(u32::from).sum()
    }
}

/// Requires something of its argument.
pub trait Report<T: Debug> {
    fn report(&self, value: T) -> String {
        format!("{value:?}")
    }
}

/// Requires something of its own associated type, which every bound on the
/// trait may then use.
pub trait Source
where
    Self::Output: Debug,
{
    type Output;
    fn get(&self) -> Self::Output;
}

pub fn describe(shape: &impl Shape) -> String {
    format!("{} with {} sides", shape.name(), shape.sides())
}
