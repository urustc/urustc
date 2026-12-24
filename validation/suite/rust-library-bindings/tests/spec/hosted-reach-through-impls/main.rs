//! A crate can keep `pub` types in private modules and still expose them. An
//! impl that others can use exposes what its header names: its bounds, and the
//! arguments of its trait and self type.
#![deny(unreachable_pub)]

mod sealed {
    // Only a bound of `impl Shelf` names it.
    pub trait Item {
        fn title(&self) -> String;
    }

    // Only the trait's argument in `impl Label` names it.
    pub struct Tag(pub u8);

    // Only the self type's argument in `impl Shelf<Blank>` names it.
    pub struct Blank;

    // No usable impl names it.
    #[cfg(unreachable_type)]
    pub struct Unused;
}

mod shelf {
    pub struct Shelf<T>(pub Vec<T>);

    // The impl's methods are methods of `Shelf`, which the crate exports.
    type Alias<T> = Shelf<T>;

    impl<T> Alias<T> {
        pub fn count(&self) -> usize {
            self.0.len()
        }
    }

    struct Closed;

    impl Closed {
        #[cfg(unreachable_method)]
        pub fn open(&self) {}

        pub(super) fn name(&self) -> &'static str {
            "closed"
        }
    }

    pub(super) fn closed() -> &'static str {
        Closed.name()
    }
}

pub use shelf::Shelf;

impl<T: sealed::Item> Shelf<T> {
    pub fn titles(&self) -> Vec<String> {
        self.0.iter().map(|item| item.title()).collect()
    }
}

impl Shelf<sealed::Blank> {}

pub trait Label<T> {
    fn label(&self) -> T;
}

impl Label<sealed::Tag> for u8 {
    fn label(&self) -> sealed::Tag {
        sealed::Tag(*self)
    }
}

impl sealed::Item for &str {
    fn title(&self) -> String {
        self.to_uppercase()
    }
}

fn main() {
    let shelf = Shelf(vec!["atlas", "poems"]);
    println!("{} {:?}", shelf.count(), shelf.titles());
    println!("{} {}", 7.label().0, shelf::closed());
    println!("{}", Shelf(vec![sealed::Blank]).count());
}
