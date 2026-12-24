//! Types whose constructors a client uses as callable values.

#[derive(Clone, Debug)]
pub struct Meters(pub u32);

#[derive(Clone, Debug)]
pub enum Shape {
    Line(Vec<Meters>),
    Box(Meters, Meters),
}

/// A constructor used in the crate that declares it.
pub fn measure() -> Box<dyn Fn(u32) -> Meters> {
    Box::new(Meters)
}
