// An item is judged by its owner's rules after expansion: an attribute
// macro may replace one that breaks them.
//# proc-macro replace --extern=proc_macro
use proc_macro::TokenStream;
#[proc_macro_attribute]
pub fn four(_: TokenStream, _: TokenStream) -> TokenStream {
    "pub fn four() -> u8 { 4 }".parse().unwrap()
}
//# bin main
#[replace::four]
unsafe extern "C" {
    type Handle<T>;
    fn defined() {}
}
fn main() {
    println!("{}", four());
}
//# output
4
