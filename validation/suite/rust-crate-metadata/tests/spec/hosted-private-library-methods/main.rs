// A private method of a library's enum takes no part in a call from
// another crate: the caller's own trait method of that name applies.
use levels::Level;

trait Value {
    fn value(&self) -> String;
}

impl Value for Level {
    fn value(&self) -> String {
        format!("level {}", self.doubled())
    }
}

/// The standard library keeps `Option::len` to itself.
trait Count {
    fn len(&self) -> &'static str;
}

impl<T> Count for Option<T> {
    fn len(&self) -> &'static str {
        if self.is_some() { "one" } else { "none" }
    }
}

fn main() {
    println!("{} and {}", Level::Low.value(), Level::High.value());
    println!("{} and {}", Some('a').len(), None::<char>.len());
}
