// A variant pattern behind an alias takes no arguments.
//# bin main
enum Slot<T> { Full(T), Empty }
type Alias<T> = Slot<T>;
fn value(slot: Slot<u8>) -> u8 {
    match slot { Alias::Full::<u8>(value) => value, Alias::Empty => 0 }
}
fn main() { println!("{}", value(Slot::Full(1))); }
//# error qualified variant does not accept generic arguments
