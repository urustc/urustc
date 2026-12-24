// The library's `Bytes` is an iterator of `u8`. `Countdown` is an iterator,
// but its items are `u16`.
use streams::Bytes;

struct Countdown(u16);

impl Iterator for Countdown {
    type Item = u16;

    fn next(&mut self) -> Option<u16> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Bytes for Countdown {}

fn main() {
    println!("{}", Countdown(3).count());
}
