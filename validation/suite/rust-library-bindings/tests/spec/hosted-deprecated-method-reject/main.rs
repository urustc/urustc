// The lint applies where a deprecated method is called, as it does where a
// path names a deprecated function. The level is that of the call.
#![deny(deprecated)]

struct Door {
    open: bool,
}

impl Door {
    #[deprecated(note = "use `is_open`")]
    fn state(&self) -> bool {
        self.open
    }

    fn is_open(&self) -> bool {
        self.open
    }
}

fn main() {
    let door = Door { open: true };
    #[allow(deprecated)]
    let before = door.state();
    println!("{before} {}", door.is_open());
    println!("{}", door.state());
}
