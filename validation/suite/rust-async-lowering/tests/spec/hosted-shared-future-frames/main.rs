//! A client holds futures that a library's functions return, and does not
//! run all of them.

use jobs::{Permit, Task, load, run, run_all, sum, task};

fn hold<T>(what: &str, value: T) {
    println!("{what} has a size: {}", size_of_val(&value) > 0);
}

fn main() {
    println!("{}", run_all());

    hold("load", load(Permit("one")));
    drop(sum(Permit("two"), Permit("three")));

    let Task { name, work } = task(Permit("four"));
    let later: Vec<Box<dyn FnOnce() -> usize>> = vec![
        Box::new(move || run(work)),
        Box::new(|| run(load(Permit("fifth")))),
    ];
    println!("{name} waits");
    println!("{:?}", later.into_iter().map(|job| job()).collect::<Vec<_>>());
}
