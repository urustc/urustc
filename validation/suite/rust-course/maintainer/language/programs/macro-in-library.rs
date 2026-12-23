//# lib m --extern=proc_macro
extern crate proc_macro;
#[proc_macro]
pub fn m(t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }
//# error the `#[proc_macro]` attribute is only usable with crates of the `proc-macro` crate type
