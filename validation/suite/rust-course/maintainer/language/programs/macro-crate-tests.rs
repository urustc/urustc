// A macro crate's own tests run in a program that is no host.
//# test m --extern=proc_macro
extern crate proc_macro;
#[proc_macro]
pub fn m(t: proc_macro::TokenStream) -> proc_macro::TokenStream { t }
fn double(x: u32) -> u32 { x * 2 }
#[test] fn doubles() { assert_eq!(double(2), 4); assert!(!proc_macro::is_available()); }
//# output

running 1 test
test doubles ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

