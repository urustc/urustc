//! Constructors of another crate's types behind `dyn Fn`.

use shapes::{Meters, Shape, measure};

type Build = Box<dyn Fn(Vec<Meters>) -> Shape>;

fn builder(closed: bool) -> Build {
    if !closed {
        return Box::new(Shape::Line);
    }
    Box::new(|mut points| {
        let last = points.pop().unwrap();
        Shape::Box(points.pop().unwrap(), last)
    })
}

fn apply(make: &mut dyn FnMut(Meters, Meters) -> Shape) -> Shape {
    make(Meters(5), Meters(6))
}

static UNIT: &(dyn Fn(u32) -> Meters + Sync) = &Meters;

fn main() {
    let lengths: Vec<Meters> = (1..3).map(measure()).collect();
    println!("{:?}", builder(false)(lengths.clone()));
    println!("{:?}", builder(true)(lengths));
    println!("{:?}", apply(&mut Shape::Box));
    println!("{:?} {:?}", UNIT(7), Some(8).map(UNIT));
}
