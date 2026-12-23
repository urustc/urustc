// A macro that panics is its caller's error.
//# proc-macro m --extern=proc_macro
extern crate proc_macro;
#[proc_macro]
pub fn boom(_: proc_macro::TokenStream) -> proc_macro::TokenStream { panic!("boom went off") }
//# bin u
fn main() { m::boom!(); }
//# error proc macro panicked
