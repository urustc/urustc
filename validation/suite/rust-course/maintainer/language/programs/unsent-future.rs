// A future that holds something of another thread.
//# bin main
use std::cell::Cell;
fn require<T: Send>(_: T) {}
fn main() {
    let value = Cell::new(1u8);
    require((1u8, async { value.get() }));
}
//# error cannot be sent between threads safely
