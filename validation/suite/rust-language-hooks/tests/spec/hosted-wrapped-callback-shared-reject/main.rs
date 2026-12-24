// `AssertUnwindSafe` implements `FnOnce` and nothing stronger. A call moves
// the wrapper, though the function pointer inside could be called again.
use std::panic::AssertUnwindSafe;

fn seven() -> u8 {
    7
}

fn twice(give: &AssertUnwindSafe<fn() -> u8>) -> u8 {
    give() + give()
}

fn main() {
    println!("{}", twice(&AssertUnwindSafe(seven)));
}
