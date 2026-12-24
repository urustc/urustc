//! An import path may start with a name that a glob and the prelude both give: they mean one item here. A name that the
//! module declares or imports by itself does shadow the prelude's.
mod facade {
    pub use std::option::Option;
    pub use std::vec::Vec;
}

mod renamed {
    use crate::facade::*;
    use Option as Maybe;
    use Vec as List;

    pub fn first(list: List<u8>) -> Maybe<u8> {
        list.first().copied()
    }
}

mod own {
    pub enum Result {
        Won,
        Lost,
    }
    use Result::{Lost, Won};

    pub fn play(roll: u8) -> &'static str {
        match if roll > 3 { Won } else { Lost } {
            Won => "won",
            Lost => "lost",
        }
    }
}

mod chosen {
    use super::own::Result;
    use Result::Won;

    pub fn wins(result: Result) -> bool {
        matches!(result, Won)
    }
}

fn main() {
    println!("{:?} {:?}", renamed::first(vec![4, 5]), renamed::first(vec![]));
    println!("{} {}", own::play(2), own::play(5));
    println!("{} {}", chosen::wins(own::Result::Won), chosen::wins(own::Result::Lost));
}
