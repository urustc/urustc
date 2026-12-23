//! Two traits whose associated types name each other: a dimension has a
//! pattern that converts back to it. An equality in a bound decides the
//! conversion's result, so a type that is no dimension converts through
//! its own implementation, not through the blanket one.
use std::fmt::Debug;

trait Dimension: Sized + Copy + Debug {
    type Pattern: IntoDimension<Dim = Self> + Debug;
    type Larger: Dimension;
    fn pattern(self) -> Self::Pattern;
    fn insert(self, axis: usize) -> Self::Larger;
}

trait IntoDimension {
    type Dim: Dimension;
    fn into_dimension(self) -> Self::Dim;
}

// Every dimension converts into itself.
impl<D: Dimension> IntoDimension for D {
    type Dim = D;
    fn into_dimension(self) -> D {
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct Line([usize; 1]);

#[derive(Clone, Copy, Debug)]
struct Plane([usize; 2]);

impl Dimension for Line {
    type Pattern = usize;
    type Larger = Plane;
    fn pattern(self) -> usize {
        self.0[0]
    }
    fn insert(self, axis: usize) -> Plane {
        match axis {
            0 => Plane([1, self.0[0]]),
            _ => Plane([self.0[0], 1]),
        }
    }
}

impl Dimension for Plane {
    type Pattern = (usize, usize);
    type Larger = Plane;
    fn pattern(self) -> (usize, usize) {
        (self.0[0], self.0[1])
    }
    fn insert(self, _: usize) -> Plane {
        self
    }
}

impl IntoDimension for usize {
    type Dim = Line;
    fn into_dimension(self) -> Line {
        Line([self])
    }
}

impl IntoDimension for (usize, usize) {
    type Dim = Plane;
    fn into_dimension(self) -> Plane {
        Plane([self.0, self.1])
    }
}

#[derive(Debug)]
struct Shape<D> {
    dim: D,
    reversed: bool,
}

trait ShapeBuilder {
    type Dim;
    fn into_shape(self) -> Shape<Self::Dim>;
    fn reverse(self) -> Shape<Self::Dim>;
}

impl<T: IntoDimension> ShapeBuilder for T {
    type Dim = T::Dim;
    fn into_shape(self) -> Shape<T::Dim> {
        let dim = self.into_dimension();
        Shape { dim, reversed: false }
    }
    fn reverse(self) -> Shape<T::Dim> {
        let shape = self.into_shape();
        Shape { reversed: true, ..shape }
    }
}

// `Shape<D>` is no dimension, so only this implementation gives its `Dim`.
impl<D: Dimension> ShapeBuilder for Shape<D> {
    type Dim = D;
    fn into_shape(self) -> Shape<D> {
        self
    }
    fn reverse(self) -> Shape<D> {
        let reversed = !self.reversed;
        let shape = self.into_shape();
        Shape { reversed, ..shape }
    }
}

fn there_and_back<D: Dimension>(dim: D) -> D {
    dim.pattern().into_dimension()
}

fn main() {
    println!("{:?}", 3usize.reverse());
    println!("{:?}", (4usize, 5usize).reverse().reverse());
    println!("{:?}", there_and_back(Line([7])));
    println!("{:?}", there_and_back(Line([7])).insert(0).pattern());
}
