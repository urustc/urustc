// A macro crate built over a library of its own, which its dependents
// neither see nor link, and `#[macro_use]` of its entries. Its private
// items are used by its entries alone.
//# lib help
pub fn shout(text: &str) -> String { text.to_uppercase() }
//# proc-macro m --extern=proc_macro
#![deny(dead_code)]
#![no_std]
extern crate std;
extern crate proc_macro;
use std::string::ToString;
mod words { pub fn quoted(text: &str) -> std::string::String { std::format!("{text:?}") } }
#[proc_macro]
pub fn shout(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    words::quoted(&help::shout(&input.to_string())).parse().unwrap()
}
//# bin u
#[macro_use] extern crate m;
mod help { pub fn shout() -> u8 { 7 } }
fn main() { println!("{} {}", shout!(hi there), help::shout()); }
//# output
HI THERE 7
