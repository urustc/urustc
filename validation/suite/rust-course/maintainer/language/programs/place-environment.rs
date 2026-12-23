//# file one.rs
// one

fn f() { let _ = env!("URUSTC_ABSENT"); }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
mod one;
mod last;
//# error in macro env at one.rs:3:18
//# at one.rs:3:18
