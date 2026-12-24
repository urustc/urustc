//! A glob import passes a macro on only to the modules that may see that import. One module can be reached by several
//! globs, so a private one on the way must not hide the macro from a path that is open.
mod arithmetic {
    macro_rules! double {
        ($value:expr) => {
            2 * $value
        };
    }
    pub(crate) use double;
}

mod shapes {
    // Only for this module: a glob of `shapes` gives `sides` and no macro.
    use crate::arithmetic::*;
    pub fn sides() -> i32 {
        double!(2)
    }
}

// The closed path comes first, then the open one.
mod prelude {
    pub(crate) use crate::shapes::*;
    pub(crate) use crate::arithmetic::*;
}

mod user {
    use crate::prelude::*;
    pub fn eight() -> i32 {
        double!(sides())
    }
}

// Both paths begin in one module: its own glob is private, the next is not.
mod facade {
    use crate::arithmetic::*;
    pub(crate) use crate::prelude::*;
    pub fn six() -> i32 {
        double!(3)
    }
}

mod client {
    use crate::facade::*;
    pub fn twelve() -> i32 {
        double!(six())
    }
}

// `left` and `right` import each other, and `hidden` enters the cycle by a private glob.
mod left {
    pub(crate) use crate::right::*;
    pub(crate) use crate::arithmetic::*;
}

mod right {
    pub(crate) use crate::left::*;
}

mod hidden {
    use crate::left::*;
    pub fn ten() -> i32 {
        double!(5)
    }
}

mod top {
    pub(crate) use crate::hidden::*;
    pub(crate) use crate::right::*;
    pub fn twenty() -> i32 {
        double!(ten())
    }
}

mod visitor {
    pub fn forty() -> i32 {
        use crate::top::*;
        double!(twenty())
    }
}

fn main() {
    println!("{} {} {}", user::eight(), client::twelve(), visitor::forty());
}
