//! The general impl covers each `T: Plain`. An impl for `[bool; 2]` stands
//! beside it: `Plain` for arrays needs `Plain` elements, whatever the length,
//! and `bool` is not one.

trait Plain {}

impl Plain for u8 {}
impl<T: Plain, const N: usize> Plain for [T; N] {}
impl<T: Plain> Plain for (T, u8) {}

trait Sample {
    fn sample() -> &'static str;
}

impl<T: Plain> Sample for T {
    fn sample() -> &'static str {
        "any bits"
    }
}

impl Sample for [bool; 2] {
    fn sample() -> &'static str {
        "two flags"
    }
}

impl Sample for [[bool; 2]; 3] {
    fn sample() -> &'static str {
        "three pairs"
    }
}

impl<const N: usize> Sample for ([bool; N], u8) {
    fn sample() -> &'static str {
        "counted flags"
    }
}

// `[u8; 2]` is `Plain`, so the general impl covers it already.
#[cfg(plain_elements)]
impl Sample for [u8; 2] {
    fn sample() -> &'static str {
        "two bytes"
    }
}

// So are the arrays of `u8` among these.
#[cfg(open_elements)]
impl<T> Sample for [(T, u8); 1] {
    fn sample() -> &'static str {
        "one pair"
    }
}

fn main() {
    println!("{} {}", u8::sample(), <[u8; 2]>::sample());
    println!("{} {}", <[bool; 2]>::sample(), <[[bool; 2]; 3]>::sample());
    println!("{}", <([bool; 4], u8)>::sample());
}
