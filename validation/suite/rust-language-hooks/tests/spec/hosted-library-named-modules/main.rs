// The root has modules named like the library's crates. A path that starts
// with `::` still names the crate, and so do the prelude, the derives and
// the library's macros, which the compiler and the library write that way.

mod alloc {
    pub fn pages() -> usize {
        3
    }
}

mod core {
    pub fn name() -> &'static str {
        "reactor"
    }
}

mod std {
    pub mod fmt {
        pub fn width() -> usize {
            7
        }
    }
}

mod parts {
    use ::std::fmt::Write as _;
    use ::std::{format as text, vec as list};

    #[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
    pub struct Part {
        pub sizes: Vec<usize>,
        pub label: String,
    }

    pub fn part() -> Part {
        let mut label = text!("{}-", crate::core::name());
        write!(label, "{}", crate::std::fmt::width()).unwrap();
        let sizes = list![1, crate::alloc::pages()];
        Part { sizes, label }
    }
}

mod nested {
    // Nearer than the root, and no crate either.
    pub mod std {
        macro_rules! two {
            () => {
                2
            };
        }
        pub(crate) use two;
    }

    pub fn three() -> i32 {
        use self::std::two;
        use ::std::assert as check;
        check!(two!() == 2);
        two!() + 1
    }
}

fn main() {
    let part = parts::part();
    let copy = part.clone();
    println!("{part:?} {}", part == copy);
    assert!(part > parts::Part::default());
    println!("{} {}", std::fmt::width(), nested::three());
}
