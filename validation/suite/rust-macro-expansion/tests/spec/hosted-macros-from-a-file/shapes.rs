//! Macros for the whole crate.
#![macro_use]

macro_rules! square {
    ($side:expr) => {
        $side * $side
    };
}

mod parts {
    #![macro_use]

    macro_rules! corners {
        () => {
            4
        };
    }
}

pub fn unit() -> u32 {
    square!(1) + corners!()
}
