//! The lowest crate of the chain.

witness::compiled!();

/// An array length in `app`, which gets it from `mid`.
pub const LIMIT: usize = 4;

/// Another array length in `app`.
pub const fn width() -> usize {
    3
}

#[macro_export]
macro_rules! label {
    () => {
        "first"
    };
}

#[inline(never)]
fn weigh(n: u32) -> u32 {
    n * 2
}

#[inline(never)]
pub fn total(n: u32) -> u32 {
    weigh(n) + 1
}

#[inline(never)]
pub fn check_all<T: Copy + Into<u32>>(all: &[T]) {
    for &each in all {
        if each.into() > 100 {
            panic!("one is too large");
        }
    }
}

pub fn largest<T: Copy + PartialOrd>(all: &[T]) -> T {
    let mut found = all[0];
    for &each in all {
        if each > found {
            found = each;
        }
    }
    found
}

#[inline]
pub fn scale(n: u32) -> u32 {
    n * 10
}

struct Needle(u32);

/// `mid` and `app` hold one by value, and neither can name its fields.
pub struct Meter {
    needle: Needle,
}

impl Meter {
    pub fn new(at: u32) -> Meter {
        Meter { needle: Needle(at) }
    }

    pub fn at(&self) -> u32 {
        self.needle.0
    }
}

#[inline(never)]
pub fn check(n: u32) {
    if n > 100 {
        panic!("{n} is too large");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_total_is_odd() {
        assert_eq!(super::total(4) % 2, 1);
    }
}
