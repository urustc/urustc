// Entries of the three kinds reached by path, re-export, rename, glob and a
// macro of the library between.
//# proc-macro m --extern=proc_macro
extern crate proc_macro;
use proc_macro::{TokenStream, TokenTree};
#[proc_macro_derive(Hello, attributes(greet))]
pub fn hello(input: TokenStream) -> TokenStream {
    let mut it = input.into_iter();
    let mut name = String::new();
    while let Some(t) = it.next() {
        if let TokenTree::Ident(i) = t && i.to_string() == "struct" {
            name = it.next().unwrap().to_string();
        }
    }
    format!("impl {name} {{ pub fn hello() -> &'static str {{ \"hello {name}\" }} }}").parse().unwrap()
}
#[proc_macro]
pub fn twice(input: TokenStream) -> TokenStream {
    let a = input.clone();
    a.into_iter().chain(input).collect()
}
#[proc_macro_attribute]
pub fn keep(attr: TokenStream, item: TokenStream) -> TokenStream {
    if attr.to_string() == "no" { TokenStream::new() } else { item }
}
#[proc_macro]
pub fn boom(_: TokenStream) -> TokenStream { panic!("boom went off") }
//# lib l
pub use m::Hello;
#[doc(hidden)] pub use m as private;
#[macro_export] macro_rules! both { ($($t:tt)*) => { $crate::private::twice! { $($t)* } } }
pub mod prelude { pub use m::{keep, twice as double}; }
//# bin u
use l::prelude::*;
#[derive(l::Hello, Debug)] #[greet] pub struct A { pub x: u8 }
#[derive(Clone, Copy)] struct B;
#[keep(no)] fn missing() {}
#[keep(yes)] fn there() -> i32 { 3 }
fn main() {
    println!("{} {:?}", A::hello(), A { x: 1 });
    let _ = B; let v = [there()]; println!("{:?}", v);
    let mut n = 0; double!(n += 1;); l::both!(n += 2;); println!("{n}");
}
//# output
hello A A { x: 1 }
[3]
6
