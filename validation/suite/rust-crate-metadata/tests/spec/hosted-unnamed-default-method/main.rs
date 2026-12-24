// The library calls `describe` on this crate's type through a trait object.
// Nothing here names that method, but the object's table needs it.
use shapes::Shape;

struct Square(u32);

impl Shape for Square {
    fn sides(&self) -> Vec<u32> {
        vec![self.0; 4]
    }
}

fn main() {
    shapes::show(&Square(3));
    let boxed: Box<dyn Shape> = Box::new(Square(5));
    shapes::show(&*boxed);
}
