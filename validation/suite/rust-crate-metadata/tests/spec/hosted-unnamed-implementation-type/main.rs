// The implementation for `Feet` applies although this crate never names that
// type: it gets a value of it from the library.
use units::Reading;

fn metres<Source>(source: Source) -> u32
where
    u32: Reading<Source>,
{
    Reading::reading(source)
}

fn main() {
    let track = units::track();
    println!("{} {}", metres(true), metres('a'));
    println!("{}", metres(track.length));
}
