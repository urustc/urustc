#![deny(unused_must_use)]

#[must_use]
trait Job {
    fn run(&self) -> u32;
}

impl Job for u32 {
    fn run(&self) -> u32 {
        self + 1
    }
}

fn job(start: u32) -> Box<dyn Job> {
    Box::new(start)
}

fn main() {
    println!("{}", job(1).run());
    // The box is what its object is.
    job(2);
}
