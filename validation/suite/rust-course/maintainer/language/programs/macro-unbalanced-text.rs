// Text with unbalanced delimiters gives the macro an error to handle. A malformed token is reported by the compiler.
//# proc-macro m --extern=proc_macro
extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn try_text(_: TokenStream) -> TokenStream {
    let results = ["(a", "a)", "(a)"].map(|text| text.parse::<TokenStream>().is_ok());
    format!("{:?}", format!("{results:?}")).parse().unwrap()
}
//# bin main
fn main() {
    println!("{}", m::try_text!());
}
//# output
[false, false, true]
