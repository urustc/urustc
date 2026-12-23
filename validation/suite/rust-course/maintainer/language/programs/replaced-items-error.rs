// The macro returns the item, which is judged then.
//# proc-macro same --extern=proc_macro
use proc_macro::TokenStream;
#[proc_macro_attribute]
pub fn same(_: TokenStream, item: TokenStream) -> TokenStream {
    item
}
//# bin main
#[same::same]
unsafe extern "C" {
    type Handle<T>;
}
fn main() {}
//# error `type`s inside `extern` blocks cannot have generic parameters
