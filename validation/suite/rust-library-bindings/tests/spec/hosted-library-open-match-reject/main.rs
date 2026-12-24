use shapes::Shape;

fn size(shape: Shape) -> u32 {
    // The library may add a variant.
    match shape {
        Shape::Circle(radius) => radius,
        Shape::Point => 0,
    }
}

fn main() {
    println!("{}", size(Shape::Circle(4)));
}
