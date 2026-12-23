//# file late.rs
// late

fn f() { undefined!(); }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
macro_rules! m { () => { mod late; } }
m!();
mod last;
//# error
//# at late.rs:3:10
