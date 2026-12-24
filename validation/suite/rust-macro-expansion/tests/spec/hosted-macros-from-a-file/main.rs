//! `#![macro_use]` can stand at the top of a module's own file. The module's
//! macros then stay in scope after its declaration, as with `#[macro_use]`
//! on the declaration.
mod shapes;

mod user {
    pub fn total() -> u32 {
        square!(3) + corners!()
    }
}

// This definition hides the one from the file from here on.
macro_rules! corners {
    () => {
        40
    };
}

fn main() {
    println!("{} {}", user::total(), corners!());
    println!("{}", shapes::unit());
}
