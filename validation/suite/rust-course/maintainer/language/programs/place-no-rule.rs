//# file one.rs
// one

macro_rules! r { (a) => {} }
fn f() { r!(b) }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
mod one;
mod last;
//# error in macro r at one.rs:4:10; defined at one.rs:3:1
//# at one.rs:4:13
