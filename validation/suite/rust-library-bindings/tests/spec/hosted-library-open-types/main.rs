//! What another crate may do with non-exhaustive types.
#![deny(unreachable_patterns)]
use shapes::{Event, Id, Shape, Size};

/// The constructor of `shapes::Id` is private, so the name is free here.
#[allow(non_snake_case)]
fn Id(number: u64) -> Id {
    shapes::id(number + 100)
}

fn describe(event: &Event) -> String {
    match event {
        Event::Resize { size: Size { width, height, .. }, .. } => format!("{width}x{height}"),
        // A tuple or unit variant has a braced pattern as well.
        Event::Close { 0: Id { 0: number, .. }, .. } => format!("close {number}"),
        Event::Tick { .. } => "tick".to_string(),
        Event::Draw(shape @ Shape::Circle(_)) => format!("circle {}", shapes::area(*shape)),
        Event::Draw(Shape::Point) => "point".to_string(),
        // Reachable: the enum may get more variants.
        Event::Draw(_) => "something new".to_string(),
    }
}

fn main() {
    let mut size = Size::default();
    size.width = 5;
    println!("{size:?} {:?}", Id(1));
    for event in &shapes::events() {
        println!("{}", describe(event));
    }
    println!("{}", shapes::area(Shape::Circle(1)));
    match shapes::check(6) {
        Ok(value) => println!("{value}"),
        // `Fault` counts as a type with values.
        Err(fault) => println!("{fault:?}"),
    }
}
