//! Another library, whose static names one of the first one's methods.

use shelf::Shelf;

pub static OPENER: fn() -> Shelf = Shelf::empty;
