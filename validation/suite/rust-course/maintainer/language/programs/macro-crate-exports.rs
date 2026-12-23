// A macro crate exports its entries alone.
//# proc-macro m --extern=proc_macro
extern crate proc_macro;
pub struct Shared;
#[proc_macro]
pub fn m(t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }
//# error `proc-macro` crate types currently cannot export any items other than functions tagged with
