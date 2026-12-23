// A trait object of one crate as its supertrait of another, and opaque
// results whose bounds project.
//# lib base
pub trait Shape {
    fn sides(&self) -> u32;
    fn name(&self) -> String {
        format!("{} sides", self.sides())
    }
}
pub trait Other {
    fn other(&self) -> &'static str {
        "other"
    }
}
pub fn describe(shape: &dyn Shape) -> String {
    shape.name()
}
//# lib middle
pub trait Solid: base::Other + base::Shape {
    fn volume(&self) -> u32;
}
pub fn halves<I>(list: I) -> impl Iterator<Item = <I::Item as Half>::Out> + Clone
where
    I: IntoIterator<IntoIter: Clone>,
    I::Item: Half,
{
    list.into_iter().map(|x| x.half())
}
pub trait Half {
    type Out: std::fmt::Debug;
    fn half(self) -> Self::Out;
}
impl Half for u32 {
    type Out = f32;
    fn half(self) -> f32 {
        self as f32 / 2.0
    }
}
//# bin main
use base::{Other, Shape};
use middle::Solid;
use std::rc::Rc;
struct Cube(u32);
impl Shape for Cube {
    fn sides(&self) -> u32 {
        6
    }
}
impl Other for Cube {}
impl Solid for Cube {
    fn volume(&self) -> u32 {
        self.0.pow(3)
    }
}
fn main() {
    let solid: Box<dyn Solid> = Box::new(Cube(3));
    println!("{} {}", solid.volume(), base::describe(&*solid));
    let other: &dyn Other = &*solid;
    println!("{}", other.other());
    let shape: Box<dyn Shape> = solid;
    println!("{}", shape.name());
    let shared: Rc<dyn Solid> = Rc::new(Cube(1));
    let shared: Rc<dyn Shape> = shared;
    println!("{}", shared.sides());
    let halves = middle::halves([1u32, 4]);
    println!("{:?} {:?}", halves.clone().next(), halves.collect::<Vec<_>>());
}
//# output
27 6 sides
other
6 sides
6
Some(0.5) [0.5, 2.0]
