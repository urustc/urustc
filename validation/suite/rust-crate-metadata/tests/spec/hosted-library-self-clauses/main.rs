//! A supertrait that a library states in a `where Self:` clause counts as one
//! in the header: an object has its methods and the types that it fixes.
use sources::{Bytes, Source, Steady};
use std::convert::Infallible;

struct Counter(u8);

impl Source for Counter {
    type Error = Infallible;
    fn read(&mut self) -> Result<u8, Infallible> {
        self.0 += 1;
        Ok(self.0)
    }
}

impl Steady for Counter {}

fn two(source: &mut dyn Steady) -> u8 {
    let Ok(first) = source.read();
    first + source.next()
}

fn main() {
    let mut counter = Counter(4);
    println!("{}", two(&mut counter));
    let steady: &mut dyn Steady = &mut counter;
    let source: &mut dyn Source<Error = Infallible> = steady;
    println!("{:?}", source.read());

    let mut bytes: Box<dyn Bytes> = Box::new([1, 2, 3].into_iter());
    println!("{:?} {}", bytes.next(), bytes.total());
}
