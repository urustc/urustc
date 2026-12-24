pub trait Named {
    fn name(&self) -> String;
}

pub trait Shape: Named {
    fn sides(&self) -> u32;
}

pub fn describe(shape: &impl Shape) -> String {
    format!("{} with {} sides", shape.name(), shape.sides())
}
