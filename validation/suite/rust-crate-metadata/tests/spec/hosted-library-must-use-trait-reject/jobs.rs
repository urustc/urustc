/// Work that somebody has to run.
#[must_use = "a job does nothing until it runs"]
pub trait Job {
    fn run(self) -> u32;
}

struct Add(u32, u32);

impl Job for Add {
    fn run(self) -> u32 {
        self.0 + self.1
    }
}

pub fn add(a: u32, b: u32) -> impl Job {
    Add(a, b)
}
