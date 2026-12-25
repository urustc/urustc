//! A macro whose expansion depends on a private function, and two that read
//! what nobody tells Cargo of.

use proc_macro::TokenStream;
use std::path::Path;

witness::compiled!();

fn chosen() -> &'static str {
    "slow"
}

#[proc_macro]
pub fn word(_: TokenStream) -> TokenStream {
    format!("{:?}", chosen()).parse().expect("a string")
}

/// The names in the folder `names` of the crate that calls it.
#[proc_macro]
pub fn names(_: TokenStream) -> TokenStream {
    let folder = std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo names the folder");
    let entries = std::fs::read_dir(Path::new(&folder).join("names")).expect("the names");
    let names = entries.map(|entry| entry.expect("a name").file_name().into_string());
    let mut names: Vec<String> = names.map(|name| name.expect("a text")).collect();
    names.sort();
    format!("{:?}", names.join(" and ")).parse().expect("a string")
}

/// The variable `SEASON`.
#[proc_macro]
pub fn season(_: TokenStream) -> TokenStream {
    let season = std::env::var("SEASON").unwrap_or("summer".to_owned());
    format!("{season:?}").parse().expect("a string")
}
