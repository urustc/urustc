// `Eq` has the supertrait `PartialEq<Self>`. An impl that compares with
// another type does not provide it.
struct Meters(u32);
struct Feet(u32);

impl PartialEq<Feet> for Meters {
    fn eq(&self, other: &Feet) -> bool {
        self.0 * 328 / 100 == other.0
    }
}

impl Eq for Meters {}

fn main() {
    println!("{}", Meters(100) == Feet(328));
}
