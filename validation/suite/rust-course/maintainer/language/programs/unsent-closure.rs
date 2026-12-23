// A failed goal of a library trait names a closure in its message.
//# bin main
use std::cell::Cell;
fn require<T: Send>(_: T) {}
fn main() {
    let value = Cell::new(1u8);
    require(Some(|| value.get()));
}
//# error cannot be sent between threads safely
