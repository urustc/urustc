//! Statics of a `no_core` crate whose type is `Sync` by that crate's `impl`.
use table::{ENTRIES, Entry};

fn shared<T: Sync>(_: &'static T) -> &'static str {
    "shared"
}

fn main() {
    let first: &'static Entry = &ENTRIES[0];
    println!("{} {} {}", shared(first), table::named(first), first.size);
    println!("{} {}", table::named(&ENTRIES[1]), ENTRIES[1].size);
    println!("{:?}", table::twice(7));
}
