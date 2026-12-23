// Closures that return a value holding a closure of another crate.

use adapters::{Shelf, adder, doubled};

fn main() {
    let shelves = [Shelf(vec![1, 2, 3]), Shelf(vec![4])];
    let large: Vec<&u32> = shelves.iter().flat_map(|shelf| shelf.large()).collect();
    let all: u32 = shelves.iter().flat_map(|shelf| doubled(&shelf.0)).sum();
    println!("{large:?} {all}");

    // The result borrows what the closure captured.
    let values = vec![5, 6];
    let again = || doubled(&values);
    println!("{:?}", again().chain(again()).collect::<Vec<_>>());

    let make = |step| (adder(step), [adder(step + 1); 2]);
    let (one, more) = make(1);
    println!("{} {}", one(1), more[1](1));

    let mut count = 0;
    let mut next = || {
        count += 1;
        adder(count)
    };
    let (first, second) = (next(), next());
    println!("{} {} {count}", first(10), second(10));
}
