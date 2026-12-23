//! A branch whose type is still being inferred takes what the bounds of its
//! own call decide before it meets the other branches: `Box<dyn Shape>` is
//! `AsRef` of one type only, so `shape.as_ref()` is a `&dyn Shape`.

use std::fmt::Debug;

trait Shape: Debug {
    fn area(&self) -> u32;
}

#[derive(Debug)]
struct Square(u32);

#[derive(Debug)]
struct Unit;

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

impl Shape for Unit {
    fn area(&self) -> u32 {
        1
    }
}

enum Stored {
    Inline(Square),
    Boxed(Box<dyn Shape>),
}

impl Stored {
    // The first arm is a `&Square`, the second a `&dyn Shape`.
    fn shape(&self) -> &dyn Shape {
        match self {
            Stored::Inline(square) => square,
            Stored::Boxed(shape) => shape.as_ref(),
        }
    }

    fn shape_mut(&mut self) -> &mut dyn Shape {
        match self {
            Stored::Boxed(shape) => shape.as_mut(),
            Stored::Inline(square) => square,
        }
    }
}

fn largest<'a>(first: &'a Box<dyn Shape>, second: &'a Box<Square>, third: bool) -> &'a dyn Shape {
    if third {
        &Unit
    } else if first.area() > second.area() {
        first.as_ref()
    } else {
        second.as_ref()
    }
}

/// Gives one kind of value for each kind of input.
trait Produce<T> {
    fn produce(self) -> T;
}

impl<'a> Produce<&'a [u8; 2]> for &'a [u8; 4] {
    fn produce(self) -> &'a [u8; 2] {
        self.first_chunk().unwrap()
    }
}

impl<'a> Produce<&'a [u8]> for &'a [u8; 3] {
    fn produce(self) -> &'a [u8] {
        &self[1..]
    }
}

// Without an expected type the branches still meet at the slice.
fn meet(kind: u8, bytes: &[u8]) -> usize {
    static FOUR: [u8; 4] = [1, 2, 3, 4];
    static THREE: [u8; 3] = [1, 2, 3];
    let found = match kind {
        0 => bytes,
        1 => FOUR.produce(),
        2 => &[],
        _ => THREE.produce(),
    };
    found.len()
}

fn main() {
    let mut stored = [Stored::Inline(Square(3)), Stored::Boxed(Box::new(Square(4)))];
    for one in &mut stored {
        println!("{:?}", one.shape());
        println!("{}", one.shape_mut().area());
    }

    let (first, second): (Box<dyn Shape>, _) = (Box::new(Square(5)), Box::new(Square(6)));
    println!("{:?} {:?}", largest(&first, &second, false), largest(&first, &second, true));

    let sizes: Vec<usize> = (0..4).map(|kind| meet(kind, &[7; 9])).collect();
    println!("{sizes:?}");

    // The elements of an array meet in the same way.
    let shapes = [first.as_ref(), &Unit, &*second];
    println!("{}", shapes.iter().map(|shape| shape.area()).sum::<u32>());
}
