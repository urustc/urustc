//! Functions marked `#[inline]`. Each crate that uses one may compile it
//! again, so they are named here in every way a function can be used.

use std::sync::atomic::{AtomicU32, Ordering};

/// All copies of this function count in the one static.
#[inline]
pub fn count() -> u32 {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    CALLS.fetch_add(1, Ordering::Relaxed) + 1
}

#[inline]
pub fn double(x: u32) -> u32 {
    add(x, x)
}

/// Private: another crate reaches it only through `double` and `STEPS`.
#[inline(always)]
fn add(x: u32, y: u32) -> u32 {
    x + y
}

#[inline]
fn triple(x: u32) -> u32 {
    add(double(x), x)
}

pub const STEPS: [fn(u32) -> u32; 2] = [double, triple];
pub static FIRST: fn(u32) -> u32 = double;

pub trait Shape {
    fn area(&self) -> u32;

    #[inline]
    fn twice(&self) -> u32 {
        double(self.area())
    }
}

/// Its derived methods are `#[inline]` too.
#[derive(Clone, Debug, PartialEq)]
pub struct Square(pub u32);

impl Shape for Square {
    #[inline]
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

pub fn unit() -> Box<dyn Shape> {
    Box::new(Square(1))
}
