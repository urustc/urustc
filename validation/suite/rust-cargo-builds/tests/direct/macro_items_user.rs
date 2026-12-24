//! `unreachable_pub` is about the `pub` of an item. The crate that wrote the
//! item is the one that can change it.
#![deny(unreachable_pub)]

mod parts {
    // The macro writes the whole function.
    #[derive(macro_items::Registered)]
    pub(crate) struct Part;

    // The macro writes the end of this function: its braces.
    #[macro_items::traced]
    pub fn size() -> u32 {
        4
    }

    // This program writes every token of this one.
    #[cfg(own_item)]
    macro_items::unchanged! {
        pub fn weight() -> u32 {
            7
        }
    }
}

fn main() {
    let _part = parts::Part;
    println!("{} {}", parts::registrations(), parts::size());
}
