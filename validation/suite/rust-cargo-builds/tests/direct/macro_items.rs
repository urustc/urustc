//! Macros that write a part of their output themselves, for
//! `macro_items_user.rs`.
extern crate proc_macro;

use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

/// Adds an item beside the type that derives it.
#[proc_macro_derive(Registered)]
pub fn registered(_: TokenStream) -> TokenStream {
    "pub fn registrations() -> u32 { 1 }".parse().unwrap()
}

/// Puts a function's body into new braces.
#[proc_macro_attribute]
pub fn traced(_: TokenStream, function: TokenStream) -> TokenStream {
    let rebuild = |tree| match tree {
        TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
            Group::new(Delimiter::Brace, body.stream()).into()
        }
        tree => tree,
    };
    function.into_iter().map(rebuild).collect()
}

/// Returns its input.
#[proc_macro]
pub fn unchanged(items: TokenStream) -> TokenStream {
    items
}
