//# proc-macro m --extern=proc_macro
extern crate proc_macro;
#[proc_macro]
fn m(t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }
//# error functions tagged with `#[proc_macro]` must be `pub`
