// `Reading` is implemented for `bool` and for a type that this crate does not
// name, so nothing says which default value is meant.
use units::Reading;

fn main() {
    let total: u32 = Reading::reading(Default::default());
    println!("{total}");
}
