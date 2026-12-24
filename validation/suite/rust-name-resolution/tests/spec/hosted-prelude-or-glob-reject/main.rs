//! The glob brings an `Option`, which does not shadow the prelude's: the second import could mean either.
mod menu {
    pub enum Option {
        Soup,
        Bread,
    }
}

use menu::*;
use Option::Soup;

fn main() {
    let _ = Soup;
}
