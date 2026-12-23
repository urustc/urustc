//# proc-macro m --extern=proc_macro
extern crate proc_macro;
mod inner {
    #[proc_macro_attribute]
    pub fn m(_: proc_macro::TokenStream, t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }
}
//# error functions tagged with `#[proc_macro_attribute]` must currently reside in the root of the crate
