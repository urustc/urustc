// `Deref` steps through a type whose bounded argument is still unknown: the
// implementation is the only one that can apply, so its target is known.

use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

trait Size {
    const N: usize;
}
struct Two;
struct Three;
impl Size for Two {
    const N: usize = 2;
}
impl Size for Three {
    const N: usize = 3;
}

struct Array<T, N>(Vec<T>, PhantomData<N>);

impl<T: Clone, N: Size> Array<Option<T>, N> {
    fn empty() -> Self {
        Array(vec![None; N::N], PhantomData)
    }
    fn full(self) -> Array<T, N> {
        Array(self.0.into_iter().flatten().collect(), PhantomData)
    }
}

impl<T, N: Size> Deref for Array<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<T, N: Size> DerefMut for Array<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

// The result fixes `T` and `N` only after both halves are written.
fn joined<N: Size>(first: u8, rest: u8) -> Array<u8, N> {
    let mut cells = Array::empty();
    let (left, right) = cells.split_at_mut(1);
    for cell in left {
        *cell = Some(first);
    }
    for cell in right {
        *cell = Some(rest);
    }
    cells.full()
}

#[derive(Clone, Copy, Debug, Default)]
struct Point {
    x: u8,
    y: u8,
}
impl Point {
    fn sum(&self) -> u8 {
        self.x + self.y
    }
}
struct Held<N>(Point, PhantomData<N>);
impl<N: Size> Held<N> {
    fn new() -> Self {
        Held(Point { x: N::N as u8, y: 0 }, PhantomData)
    }
}
impl<N: Size> Deref for Held<N> {
    type Target = Point;
    fn deref(&self) -> &Point {
        &self.0
    }
}
impl<N: Size> DerefMut for Held<N> {
    fn deref_mut(&mut self) -> &mut Point {
        &mut self.0
    }
}

fn doubled(point: &Point) -> u8 {
    point.x * 2
}

// A field, a method, an operand of `*` and a coercion.
fn moved<N: Size>() -> Held<N> {
    let mut held = Held::new();
    held.y += 10;
    held.y = held.sum() + doubled(&held);
    let copy: Point = *held;
    println!("{copy:?}");
    held
}

fn main() {
    println!("{:?} {:?}", &*joined::<Two>(1, 2), &*joined::<Three>(3, 4));
    println!("{} {}", moved::<Two>().sum(), moved::<Three>().sum());
}
