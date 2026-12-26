use proc_macro::{Literal, TokenStream, TokenTree};

/// A string in capitals.
#[proc_macro]
pub fn shout(input: TokenStream) -> TokenStream {
    let text = input.to_string();
    let text = text.trim_matches('"').to_uppercase();
    TokenTree::from(Literal::string(&text)).into()
}
