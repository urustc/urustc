//# file one.rs
// one

macro_rules! r { () => { r!() } }
fn f() { r!() }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
mod one;
mod last;
//# error
//# at one.rs:3:26
