//# file one.rs
// one

fn f() { include!("body.in"); }
//# file body.in


1 + undefined!()
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
mod one;
mod last;
//# error in macro include at one.rs:3:10
//# at body.in:3:5
