use std::fmt::Debug;

/// Its method names an object of its own subtrait.
pub trait Shape: Debug + Send + Sync {
    fn as_solid(&self) -> Option<&dyn Solid>;
}

pub trait Solid: Shape {
    fn volume(&self) -> u32;
}

#[derive(Debug)]
struct Cube(u32);

impl Shape for Cube {
    fn as_solid(&self) -> Option<&dyn Solid> {
        Some(self)
    }
}

impl Solid for Cube {
    fn volume(&self) -> u32 {
        self.0.pow(3)
    }
}

pub fn cube(side: u32) -> Box<dyn Solid> {
    Box::new(Cube(side))
}
