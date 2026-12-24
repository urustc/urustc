pub struct Outline {
    text: String,
}

pub trait Shape {
    fn sides(&self) -> Vec<u32>;

    fn describe(&self) -> Outline {
        let sides = self.sides();
        let around: u32 = sides.iter().sum();
        Outline { text: format!("{} sides, {around} around", sides.len()) }
    }
}

pub fn show(shape: &dyn Shape) {
    println!("{}", shape.describe().text);
}
