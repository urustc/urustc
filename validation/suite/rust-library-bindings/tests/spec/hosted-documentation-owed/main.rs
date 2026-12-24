//! `doc(hidden)` takes an item out of the documentation, so neither the item
//! nor what is in it owes any. An `extern` block's lint attributes apply to its
//! items, and a field's to the field.
#![deny(missing_docs, dead_code)]

/// Helpers for the crate's macros.
#[doc(hidden)]
pub mod support {
    pub trait Sealed {}

    pub struct Pair {
        pub first: u8,
        pub second: u8,
    }

    impl Pair {
        pub fn total(&self) -> u8 {
            self.first + self.second
        }
    }

    // A level inside the hidden item applies again.
    #[cfg(asked_again)]
    #[deny(missing_docs)]
    pub fn documented() {}
}

/// Has documentation, like each of its variants that is shown.
pub enum State {
    /// Ready to use.
    Ready,
    #[doc(hidden)]
    Reserved { bits: u8 },
}

/// A point.
pub struct Point {
    /// The column.
    pub x: i32,
    #[allow(missing_docs)]
    pub y: i32,
    #[cfg(undocumented_field)]
    pub z: i32,
}

// The allowance covers `abs` and `labs`, which this crate does not call.
#[allow(missing_docs, dead_code)]
unsafe extern "C" {
    pub safe fn abs(value: i32) -> i32;
    safe fn labs(value: i64) -> i64;
}

// Without one, both lints apply.
#[cfg(unused_foreign_function)]
unsafe extern "C" {
    safe fn llabs(value: i64) -> i64;
}

/// Its methods are documented where they are shown.
pub struct Counter(u32);

#[doc(hidden)]
impl Counter {
    pub fn raw(&self) -> u32 {
        self.0
    }
}

fn main() {
    let pair = support::Pair { first: 2, second: 3 };
    let point = Point {
        x: 1,
        y: 2,
        #[cfg(undocumented_field)]
        z: 3,
    };
    println!("{} {}", pair.total(), point.x + point.y);
    println!("{} {}", Counter(7).raw(), abs(-4));
    for state in [State::Ready, State::Reserved { bits: 5 }] {
        match state {
            State::Ready => println!("ready"),
            State::Reserved { bits } => println!("reserved {bits}"),
        }
    }
}
