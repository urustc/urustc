//! A macro whose expansion depends on a private function.

use proc_macro::TokenStream;

witness::compiled!();

fn chosen() -> &'static str {
    "slow"
}

#[proc_macro]
pub fn word(_: TokenStream) -> TokenStream {
    format!("{:?}", chosen()).parse().expect("a string")
}
