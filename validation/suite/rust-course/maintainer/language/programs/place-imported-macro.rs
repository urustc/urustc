//# lib dep
#[macro_export] macro_rules! nested { () => { missing_macro!() } }
#[macro_export] macro_rules! refuse { ($t:tt) => { compile_error!("no way") } }
//# file one.rs
// one

fn f() { dep::nested!(); }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
mod one;
mod last;
//# error in macro nested at one.rs:3:10
//# at one.rs:3:10
