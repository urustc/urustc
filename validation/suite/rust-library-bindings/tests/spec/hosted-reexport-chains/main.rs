//! A public path to an item may pass several `pub use` declarations. Each of
//! them is part of the path, also in a module that no path names.
#![deny(unreachable_pub)]

mod shapes {
    // The crate root takes `Circle` from here.
    pub use round::Circle;
    // It takes both of these through its glob, under their last names.
    pub use straight::Line as Segment;
    pub use straight::*;

    mod round {
        pub struct Circle(pub u32);
    }

    mod straight {
        pub struct Line(pub u32);

        pub fn double(line: Line) -> Line {
            Line(line.0 * 2)
        }
    }
}

mod colors {
    // A path to a variant alone also exposes its enum.
    pub use palette::Color::{Blue, Red};

    // Nothing takes `Shade` from here.
    #[cfg(unused_reexport)]
    pub use palette::Shade;

    mod palette {
        #[cfg(unused_reexport)]
        pub struct Shade;

        #[derive(Debug)]
        pub enum Color {
            Red,
            Blue,
        }
    }
}

mod tools {
    #[cfg(not(private_import))]
    pub(super) use std::cmp::max;

    // The root's own import of it makes no public path.
    #[cfg(private_import)]
    pub use std::cmp::max;
}

pub use colors::{Blue, Red};
pub use shapes::Circle;
pub use shapes::*;
use tools::max;

fn main() {
    let line: Segment = double(Line(4));
    println!("{} {}", Circle(3).0, line.0);
    println!("{:?} {:?} {}", Red, Blue, max(6, 7));
}
