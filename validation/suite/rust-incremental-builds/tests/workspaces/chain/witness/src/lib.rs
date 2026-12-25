//! Tells the test which crates a compiler really compiles.

use proc_macro::TokenStream;
use std::fs::OpenOptions;
use std::io::Write;

/// Adds the crate's name to the file that `WITNESS` names, and expands to
/// nothing. A crate that is reused does not expand its macros.
#[proc_macro]
pub fn compiled(_: TokenStream) -> TokenStream {
    if let Some(path) = std::env::var_os("WITNESS") {
        let name = std::env::var("CARGO_CRATE_NAME").expect("Cargo names the crate");
        let file = OpenOptions::new().create(true).append(true).open(path);
        let line = format!("{name}\n");
        file.expect("the witness").write_all(line.as_bytes()).expect("a line");
    }
    TokenStream::new()
}
