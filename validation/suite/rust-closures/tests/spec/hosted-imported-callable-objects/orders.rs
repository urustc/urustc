//! A library whose constructors and functions a client takes as values.

#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    Attack(Vec<(u8, u8)>),
    Block(Vec<(u8, u8)>),
    Wait(u32),
}

#[derive(Debug, PartialEq)]
pub struct Distance(pub f64, pub &'static str);

impl Distance {
    #[inline]
    pub fn doubled(self) -> Distance {
        Distance(self.0 * 2.0, self.1)
    }

    pub fn is_far(&self) -> bool {
        self.0 > 10.0
    }
}

#[inline]
pub fn next(x: u32) -> u32 {
    x + 1
}

pub fn previous(x: u32) -> u32 {
    x - 1
}
