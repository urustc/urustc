// The library's `Shape` has the supertrait `Named`, which `Square` does not
// implement.
use shapes::Shape;

struct Square;

impl Shape for Square {
    fn sides(&self) -> u32 {
        4
    }
}

fn main() {
    println!("{}", Square.sides());
}
