//! Types that may get more fields or variants in a later version.

#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Id(pub u64);

#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Circle(u32),
    Point,
}

#[derive(Debug)]
pub enum Event {
    #[non_exhaustive]
    Resize { size: Size, by: Id },
    #[non_exhaustive]
    Close(Id),
    #[non_exhaustive]
    Tick,
    Draw(Shape),
}

/// An enum without variants yet.
#[non_exhaustive]
#[derive(Debug)]
pub enum Fault {}

pub fn id(number: u64) -> Id {
    Id(number)
}

pub fn events() -> Vec<Event> {
    let size = Size { width: 3, height: 4 };
    let shapes = [Shape::Circle(2), Shape::Point];
    let mut events = vec![Event::Resize { size, by: Id(7) }, Event::Close(Id(8)), Event::Tick];
    events.extend(shapes.map(Event::Draw));
    events
}

/// In this crate, the types are complete.
pub fn area(shape: Shape) -> u32 {
    match shape {
        Shape::Circle(radius) => 3 * radius * radius,
        Shape::Point => 0,
    }
}

pub fn check(value: u8) -> Result<u8, Fault> {
    Ok(value)
}
