// `$crate` in a macro's input is one identifier. A procedural macro may return it, and it still names the crate of the
// `macro_rules!` body that wrote it.
//# proc-macro m --extern=proc_macro
extern crate proc_macro;
use proc_macro::{Group, TokenStream, TokenTree};

fn rebuilt(input: TokenStream) -> TokenStream {
    input
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Group(group) => {
                let mut copy = Group::new(group.delimiter(), rebuilt(group.stream()));
                copy.set_span(group.span());
                TokenTree::Group(copy)
            }
            tree => tree,
        })
        .collect()
}

#[proc_macro]
pub fn same(input: TokenStream) -> TokenStream {
    rebuilt(input)
}

#[proc_macro_attribute]
pub fn keep(_: TokenStream, item: TokenStream) -> TokenStream {
    rebuilt(item)
}

#[proc_macro]
pub fn words(input: TokenStream) -> TokenStream {
    let words = input.into_iter().filter(|tree| matches!(tree, TokenTree::Ident(_)));
    format!("{:?}", words.map(|word| word.to_string()).collect::<Vec<_>>().join(" ")).parse().unwrap()
}
//# lib l
pub use m;

pub fn number() -> u32 {
    100
}

#[macro_export]
macro_rules! direct {
    () => { $crate::m::same! { $crate::number() + { $crate::number() } } };
}

// The captured expression is a group that the macro rebuilds as well.
#[macro_export]
macro_rules! captured {
    () => { $crate::captured!($crate::number() + 1) };
    ($value:expr) => { $crate::m::same! { $value + 5 } };
}

#[macro_export]
macro_rules! function {
    ($name:ident) => { #[$crate::m::keep] fn $name() -> u32 { $crate::number() + 2 } };
}

// The new macro's `$crate` names this crate too.
#[macro_export]
macro_rules! define {
    () => { $crate::m::same! { macro_rules! defined { () => { $crate::number() + 3 } } } };
}

#[macro_export]
macro_rules! words {
    () => { $crate::m::words! { $crate::number } };
}
//# bin main
fn number() -> u32 {
    7
}

macro_rules! own {
    () => { l::m::same! { $crate::number() } };
}

// Written in an item's own text it is two tokens, for the macro that the item defines.
#[l::m::keep]
mod inner {
    macro_rules! outer {
        () => { $crate::number() + 1 };
    }
    pub fn call() -> u32 {
        outer!()
    }
}

l::function!(made);
l::define!();

fn main() {
    println!("{} {} {} {}", l::direct!(), l::captured!(), made(), defined!());
    println!("{} {} {}", own!(), inner::call(), l::words!());
}
//# output
200 106 102 103
7 8 $crate number
