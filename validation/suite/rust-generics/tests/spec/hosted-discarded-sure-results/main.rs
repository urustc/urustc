//! A result whose error type has no values is as good as its value.
#![deny(unused_must_use)]
use std::convert::Infallible;
use std::ops::ControlFlow;

enum Never {}

fn log(line: &str) -> Result<(), Infallible> {
    println!("{line}");
    Ok(())
}

fn count(numbers: &[u32]) -> ControlFlow<Never, usize> {
    println!("{}", numbers.len());
    ControlFlow::Continue(numbers.len())
}

fn main() {
    log("first");
    count(&[1, 2, 3]);
    let Ok(()) = log("last");
}
