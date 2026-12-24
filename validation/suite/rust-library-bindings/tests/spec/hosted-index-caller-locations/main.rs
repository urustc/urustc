//! The caller location of an overloaded index is its opening bracket, also
//! after a macro call. An operator's location is where the operation starts.

use std::ops::{Add, Index};
use std::panic::Location;

#[derive(Clone, Copy)]
struct Row;

impl Index<usize> for Row {
    type Output = Row;

    #[track_caller]
    fn index(&self, at: usize) -> &Row {
        println!("index {at} at {}", place());
        &Row
    }
}

impl Add for Row {
    type Output = Row;

    #[track_caller]
    fn add(self, _: Row) -> Row {
        println!("add at {}", place());
        Row
    }
}

#[track_caller]
fn place() -> String {
    let at = Location::caller();
    format!("{}:{}", at.line(), at.column())
}

macro_rules! row {
    ($($part:tt)*) => {
        Row
    };
}

macro_rules! first {
    ($row:expr, $at:expr) => {
        $row[$at]
    };
}

macro_rules! sum {
    ($left:expr, $right:expr) => {
        $left + $right
    };
}

macro_rules! same {
    ($value:expr) => {
        $value
    };
}

fn main() {
    let row = Row;
    let _ = row[1];
    let _ = row!()[2];
    let _ = row!["]", '[', [0]] /* [ */
        [same!(3)];
    let _ = same!(row!(4))[4][5];
    let _ = (row!())[6];

    // The syntax of these is the macro's.
    let _ = first!(row!(), 7);
    let _ = sum!(row!(), row!());

    let _ = row!() + row;
    let _ = row + row!();
}
