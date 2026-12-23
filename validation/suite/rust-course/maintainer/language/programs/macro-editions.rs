// A token has the edition of the crate whose macro wrote it: `::core` is a
// crate where a 2021 macro (a derive, a rule or a procedural macro) spells
// it, and the root's own name in a crate of 2015.
//# lib new --edition=2021
#[macro_export]
macro_rules! less {
    () => {
        ::core::cmp::Ordering::Less
    };
}
#[macro_export]
macro_rules! kind {
    ($e:expr) => {
        1
    };
    (_) => {
        2
    };
}
#[macro_export]
macro_rules! arrays {
    ($a:expr) => {
        by_value($a.into_iter())
    };
}
//# lib old --edition=2015
#[macro_export]
macro_rules! root {
    () => {
        ::seven()
    };
}
//# proc-macro derive --edition=2021 --extern=proc_macro
use proc_macro::TokenStream;
#[proc_macro_derive(Five)]
pub fn five(_: TokenStream) -> TokenStream {
    "impl ::core::convert::From<S> for u8 { fn from(_: S) -> u8 { 5 } }".parse().unwrap()
}
//# bin main --edition=2015
#[macro_use]
extern crate new;
#[macro_use]
extern crate old;
#[macro_use]
extern crate derive;

pub fn seven() -> u8 {
    7
}

#[derive(Clone, Debug, PartialEq, Five)]
struct S {
    x: u8,
}

trait Items {
    fn name(self) -> &'static str;
}
impl Items for std::array::IntoIter<u8, 2> {
    fn name(self) -> &'static str {
        "array"
    }
}
fn by_value<I: Items>(i: I) -> &'static str {
    i.name()
}

mod inner {
    pub fn root() -> u8 {
        root!()
    }
}

fn main() {
    let s = S { x: 3 };
    let made = u8::from(s.clone());
    println!(
        "{:?} {} {:?} {} {} {} {:?} {}",
        less!(),
        inner::root(),
        s,
        made,
        kind!(1 + 1),
        kind!(_),
        [1u8, 2],
        arrays!([1u8, 2])
    );
}
//# output
Less 7 S { x: 3 } 5 1 2 [1, 2] array
