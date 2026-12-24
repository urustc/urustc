// A negative impl promises that a type never implements a trait. It has no
// members and does not need the trait's supertraits.
#![feature(negative_impls)]

trait Readable {
    fn read(&self) -> u8;
}

trait Shared: Readable {}

struct Port;
impl !Shared for Port {}

struct File(u8);
impl !Shared for File {}
impl !Copy for File {}
impl Readable for File {
    fn read(&self) -> u8 {
        self.0
    }
}

fn main() {
    let _port = Port;
    println!("{}", File(7).read());
}
