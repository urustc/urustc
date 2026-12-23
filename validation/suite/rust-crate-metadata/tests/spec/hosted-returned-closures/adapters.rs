// Functions whose results hold closures of this crate.

pub fn adder(step: u32) -> impl Fn(u32) -> u32 + Copy {
    move |value| value + step
}

pub fn doubled(values: &[u32]) -> impl Iterator<Item = u32> + '_ {
    values.iter().map(|value| value * 2)
}

pub struct Shelf(pub Vec<u32>);

impl Shelf {
    pub fn large(&self) -> impl Iterator<Item = &u32> + '_ {
        self.0.iter().filter(|value| **value > 1)
    }
}
