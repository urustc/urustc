//# proc-macro m --extern=proc_macro
extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn try_text(_: TokenStream) -> TokenStream {
    let _ = "\"open".parse::<TokenStream>();
    TokenStream::new()
}
//# lib l
m::try_text! {}
//# error unterminated quoted literal in text lexed by `from_str`
