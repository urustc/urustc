//# file mac.rs
// the macro
macro_rules! w { ($($t:tt)*) => { missing::warn!($($t)*) } }
//# file one.rs



fn f() { w!("a"); }
//# file last.rs
// The file read last: where every one of these errors was reported.
// It is longer than the others, so that each offset is in it: xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
//# lib client
#[macro_use]
mod mac;
mod one;
mod last;
//# error in macro w at one.rs:4:10; defined at mac.rs:2:1
//# at mac.rs:2:35
